# nix_view — Índice de Tarefas

> Fonte da verdade. Atualizar status aqui ao iniciar/completar cada tarefa.

## Status

| ID | Título | Status | Notas |
|---|---|---|---|
| [01](./01-project-setup.md) | Setup do projeto (flake.nix + Cargo) | `done` | |
| [02](./02-backend-skeleton.md) | Esqueleto do backend (Axum, rotas básicas) | `done` | depende de 01 |
| [03](./03-systemd-dbus.md) | Integração D-Bus / systemd | `done` | depende de 02 |
| [04](./04-nix-introspection.md) | Introspecção do flake.nix (`nix eval`, cache) | `done` | depende de 02 |
| [05](./05-frontend.md) | Frontend HTMX (dashboard, lista de serviços) | `done` | depende de 02 |
| [06](./06-nixos-module.md) | Módulo NixOS (`nixosModules.default`) | `done` | depende de 01, 07 |
| [07](./07-packaging.md) | Empacotamento Nix (`packages.default`, devShell) | `done` | depende de 01 |
| [08](./08-polish.md) | Polish: logs, filtragem, detalhes de serviço | `done` | depende de 03, 05 |

## Legenda

- `pending` — não iniciada
- `in_progress` — em andamento
- `done` — concluída
- `blocked` — bloqueada (motivo nas notas)

## Decisões de Arquitetura

- **Backend**: Rust + Axum (binário estático, D-Bus binding maduro via `zbus`)
- **Frontend**: HTMX + HTML puro (sem build step, sem framework)
- **Porta padrão**: 8177
- **Cache de `nix eval`**: resultado armazenado em memória, revalidado a cada 60s em background

## Histórico

| Data | Evento |
|---|---|
| 2026-06-21 | Projeto iniciado; pesquisa de viabilidade concluída; estrutura criada |
| 2026-06-21 | Tasks 06, 07, 08 implementadas — projeto completo |
