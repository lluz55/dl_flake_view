# Task 08 — Polish: Logs, Filtros, Detalhes

**Status**: `pending`
**Depende de**: 03, 05
**Bloqueia**: —

## Objetivo

Funcionalidades de qualidade de vida: visualização de logs de serviço, filtros no dashboard, página de detalhes, e indicadores de saúde do sistema.

## Itens

- [ ] **Logs de serviço**:
  - `GET /api/services/{name}/logs?lines=50` — executa `journalctl --unit={name} -n 50 --output=json`
  - Frontend: botão "Ver logs" abre panel HTMX inline com as últimas linhas
- [ ] **Filtros**:
  - Filtrar por estado: active / failed / inactive
  - Busca por nome (JS nativo, sem request ao backend)
  - Mostrar/ocultar serviços do tipo `.timer`, `.socket`
- [ ] **Detalhes de serviço** (modal ou expansão inline):
  - PID, usuário, tempo de início, restarts
  - Comando `ExecStart`
  - `GET /api/services/{name}` — consulta `org.freedesktop.systemd1.Unit` properties
- [ ] **Ações básicas** (opcional, requer sudo/polkit):
  - Restart service: `POST /api/services/{name}/restart`
  - Stop/start: endpoints correspondentes
  - Exibir aviso "ação requer privilégios"
- [ ] **Health do sistema**:
  - Contadores no header: X ativos, Y com falha, Z inativos
  - Refresh timestamp ("atualizado há 3s")

## Critério de Conclusão

Dashboard mostra logs inline de qualquer serviço com um clique.
Filtro por nome funciona em tempo real.
Contadores de estado no header.

## Notas

- Ações de restart/stop são **opcionais** e **requerem cuidado** com segurança — o daemon roda como `DynamicUser`, sem permissão para controlar outros serviços por padrão
- Se implementar ações: usar polkit ou `systemd-run --user` com permissões explícitas no módulo NixOS
- Logs via `journalctl`: usar `--no-pager --output=short-iso` para formato legível no browser
