# AGENTS.md — nix_view

## Propósito

`nix_view` é um dashboard web para visualização de serviços e aplicações declaradas em um `flake.nix` NixOS. Expõe localmente um servidor HTTP que mostra o que está rodando, parado ou declarado no sistema.

## Arquitetura

```
flake.nix (NixOS module)
    └── systemd service: nix_view (daemon)
            ├── Backend HTTP (Rust + Axum)  :8177
            │       ├── GET /api/services     ← status runtime via D-Bus systemd
            │       ├── GET /api/flake        ← saída de `nix flake show --json`
            │       └── GET /api/config       ← `nix eval` sobre nixosConfiguration
            └── Frontend (HTMX + HTML/CSS minimal)
                    └── Dashboard: lista de serviços com status ao vivo
```

## Stack de Tecnologia

| Camada | Escolha | Justificativa |
|---|---|---|
| Backend | Rust + Axum | Templates NixOS prontos; binário estático; D-Bus binding maduro (`zbus`) |
| Frontend | HTMX + HTML puro | Sem build step; polling simples; zero JS framework overhead |
| Integração NixOS | `nixosModules` no flake | Padrão do ecossistema; fácil inclusão em qualquer config |
| Empacotamento | `nix build` + `packages.default` | Reproduzível; sem runtime deps externas |

## APIs e Comandos Usados

### Flake introspection (estático, em startup)
```bash
nix flake show --json         # lista outputs do flake
nix eval '.#nixosConfigurations.<host>.config.services' --json
```

### Runtime service status (dinâmico, por requisição)
- **D-Bus**: interface `org.freedesktop.systemd1` via `zbus` (Rust)
- Queries: `ListUnits`, `GetUnit`, propriedades `ActiveState` e `SubState`
- Alternativa fallback: `systemctl list-units --output=json` via subprocess

### Logs
- `journalctl --unit=<name> -n 50 --output=json` via subprocess

## Estrutura de Diretórios

```
nix_view/
├── flake.nix                  # ponto de entrada NixOS + dev shell
├── flake.lock
├── AGENTS.md                  # este arquivo
├── docs/
│   └── tasks/                 # plano e rastreamento de tarefas
│       └── 00-index.md        # fonte da verdade (status de todas as tasks)
├── crates/
│   └── nix_view/              # crate Rust principal
│       ├── src/
│       │   ├── main.rs
│       │   ├── api/           # handlers Axum
│       │   ├── systemd.rs     # D-Bus client
│       │   └── nix.rs         # subprocess nix eval/show
│       └── Cargo.toml
└── frontend/
    ├── index.html             # dashboard principal
    ├── style.css
    └── htmx.min.js            # vendored, sem CDN
```

## Convenções de Código

- Rust: sem `unwrap()` em código de produção; usar `anyhow::Result` para erros
- Nenhum comentário óbvio; comentar apenas invariantes não-óbvias
- Sem abstrações prematuras: implementar o caminho direto primeiro
- Frontend: sem frameworks JS; HTMX para polling e interatividade
- Variáveis de ambiente: `NIX_VIEW_PORT` (default 8177), `NIX_VIEW_FLAKE` (path do flake, default `/etc/nixos`)

## Integração NixOS

O módulo NixOS gerado pelo projeto expõe:

```nix
# em qualquer flake.nix de configuração NixOS:
{
  inputs.nix_view.url = "github:user/nix_view";

  outputs = { nixpkgs, nix_view, ... }: {
    nixosConfigurations.hostname = nixpkgs.lib.nixosSystem {
      modules = [
        nix_view.nixosModules.default
        { services.nix_view.enable = true; }
      ];
    };
  };
}
```

## Restrições Importantes

- **Cache obrigatório**: `nix eval` pode levar 2–10s em configs grandes; resultado deve ser cacheado e revalidado em background
- **Permissões D-Bus**: o módulo NixOS deve garantir que o usuário do serviço tenha acesso ao bus do systemd
- **Sem root**: o daemon roda como usuário dedicado `nix-view`; acesso ao D-Bus via política polkit se necessário
- **Porta não privilegiada**: 8177 (>1024), sem necessidade de capabilities especiais

## Projetos de Referência

- [Thymis](https://github.com/Thymis-io/thymis) — dashboard NixOS mais completo (multi-device)
- [nix-inspect](https://github.com/bluskript/nix-inspect) — inspeção de config NixOS (TUI)
- [nix-topology](https://github.com/oddlama/nix-topology) — diagramas de infra a partir de flake
- [services-flake](https://github.com/juspay/services-flake) — serviços declarativos via flake-parts
