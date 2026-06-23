# Task 03 — Integração D-Bus / systemd

**Status**: `pending`
**Depende de**: 02
**Bloqueia**: 08

## Objetivo

Implementar `src/systemd.rs` que consulta o D-Bus do systemd para obter status real dos serviços em tempo de execução.

## Itens

- [ ] Dependência: `zbus = { version = "4", features = ["tokio"] }`
- [ ] `src/systemd.rs`:
  - Struct `SystemdClient` com conexão D-Bus (session ou system bus)
  - `list_units()` — chama `org.freedesktop.systemd1.Manager.ListUnits`
  - Mapeia resultado para `Vec<ServiceInfo>`
  - Filtra apenas units `.service` (ignorar `.socket`, `.timer`, `.target` por padrão, mas guardar flag)
- [ ] `src/api/services.rs` — substituir stub por chamada real ao `SystemdClient`
- [ ] Tratamento de erro se D-Bus não disponível (retorna erro 503 com mensagem clara)
- [ ] Struct `ServiceInfo` em `src/models.rs`:
  ```rust
  pub struct ServiceInfo {
      pub name: String,
      pub description: String,
      pub load_state: String,    // "loaded" | "not-found" | "masked"
      pub active_state: String,  // "active" | "inactive" | "failed" | "activating"
      pub sub_state: String,     // "running" | "dead" | "exited" | ...
      pub unit_file_state: String, // "enabled" | "disabled" | "static"
  }
  ```
- [ ] Fallback: se D-Bus falhar, tentar `systemctl list-units --output=json` via `tokio::process::Command`

## Critério de Conclusão

`curl localhost:8177/api/services` retorna lista real de serviços do systemd do sistema host com `active_state` e `sub_state` corretos.

## Notas

- Bus a usar: **system bus** (`zbus::Connection::system().await`) — serviços NixOS rodam no system bus
- `ListUnits` retorna `Vec<(name, description, load_state, active_state, sub_state, follow_unit, object_path, job_id, job_type, job_object_path)>`
- Referência D-Bus: `org.freedesktop.systemd1` interface documentada em freedesktop.org
