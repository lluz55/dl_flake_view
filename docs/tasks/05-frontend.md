# Task 05 — Frontend HTMX (Dashboard)

**Status**: `pending`
**Depende de**: 02 (stub), 03 e 04 (dados reais)
**Bloqueia**: 08

## Objetivo

Dashboard web minimalista com HTMX. Exibe lista de serviços com status colorido, informações do flake, e atualização automática a cada 5 segundos.

## Itens

- [ ] `frontend/index.html` — layout principal:
  - Header: nome do host + path do flake
  - Seção "Flake": inputs, nixosConfigurations, devShells
  - Seção "Serviços": tabela com nome, descrição, estado, sub-estado
  - Badge colorido por estado (verde=active, vermelho=failed, cinza=inactive)
  - Auto-refresh via `hx-trigger="every 5s"` na tabela de serviços
- [ ] `frontend/style.css` — CSS mínimo:
  - Sem framework CSS (sem Bootstrap/Tailwind)
  - Paleta: fundo escuro (#1a1a2e), texto claro, badges por cor de estado
  - Responsivo básico (funciona em desktop, legível em mobile)
- [ ] `frontend/htmx.min.js` — HTMX vendored (baixar htmx 2.x, sem CDN externo)
- [ ] Backend: nova rota `GET /api/services/html` — retorna fragmento HTML da tabela (para HTMX swapping)
- [ ] Backend: servir arquivos estáticos com `tower_http::services::ServeDir` ou `include_str!` embutido
  - **Preferir embutido** (`include_str!` / `include_bytes!`) para binário self-contained
- [ ] Filtros no frontend: checkbox para mostrar/ocultar serviços inativos

## Critério de Conclusão

Abrir `http://localhost:8177` no browser mostra dashboard com serviços reais, atualizando a cada 5s sem reload da página.

## Layout Esperado

```
┌─────────────────────────────────────────────────────┐
│  nix_view  │  hostname: mymachine  │  /etc/nixos    │
├─────────────────────────────────────────────────────┤
│  FLAKE                                              │
│  inputs: nixpkgs, home-manager, nix_view            │
│  configs: mymachine                                 │
├─────────────────────────────────────────────────────┤
│  SERVIÇOS                        [x] mostrar inativos│
│  ┌──────────────────┬─────────┬──────────┐          │
│  │ Nome             │ Estado  │ Sub-estado│          │
│  ├──────────────────┼─────────┼──────────┤          │
│  │ nginx.service    │ ● active│ running  │          │
│  │ sshd.service     │ ● active│ running  │          │
│  │ cups.service     │ ○ inact.│ dead     │          │
│  │ fail2ban.service │ ✗ failed│ failed   │          │
│  └──────────────────┴─────────┴──────────┘          │
└─────────────────────────────────────────────────────┘
```

## Notas

- HTMX 2.x: baixar de `unpkg.com/htmx.org/dist/htmx.min.js` e commitar em `frontend/`
- Sem JavaScript custom além do HTMX (manter simples)
- Acessibilidade básica: usar `<table>` semântica, não `<div>` para grid de dados
