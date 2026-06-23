# Task 04 — Introspecção do flake.nix

**Status**: `pending`
**Depende de**: 02
**Bloqueia**: 05, 08

## Objetivo

Implementar `src/nix.rs` que executa `nix flake show --json` e `nix eval` para extrair metadados estáticos do flake, com cache em memória para não bloquear requests.

## Itens

- [ ] Dependências adicionais: `tokio::sync::RwLock` (std), `chrono` (timestamp de cache)
- [ ] `src/nix.rs`:
  - `FlakeCache` — struct com `Arc<RwLock<Option<FlakeInfo>>>` + timestamp
  - `FlakeCache::refresh()` — executa `nix flake show --json` via `tokio::process::Command`, parseia JSON, atualiza cache
  - `FlakeCache::get()` — retorna cache se fresher que 60s, senão dispara refresh em background e retorna valor anterior (se existir) ou aguarda
  - Variável de ambiente `NIX_VIEW_FLAKE` define o path do flake (default: `/etc/nixos`)
- [ ] `FlakeInfo` struct:
  ```rust
  pub struct FlakeInfo {
      pub path: String,
      pub inputs: Vec<String>,         // nomes dos inputs
      pub nixos_configurations: Vec<String>,
      pub packages: Vec<String>,
      pub dev_shells: Vec<String>,
      pub nixos_modules: Vec<String>,
      pub cached_at: DateTime<Utc>,
  }
  ```
- [ ] `src/api/flake.rs` — substituir stub por `FlakeCache::get()`
- [ ] Cache inicializado no startup do servidor (warm-up na primeira request)
- [ ] Timeout de 30s no subprocess `nix` (configs grandes podem demorar)

## Critério de Conclusão

`curl localhost:8177/api/flake` retorna metadados reais do flake em `/etc/nixos` (ou path configurado via `NIX_VIEW_FLAKE`).
Segunda request retorna em <10ms (cache hit).

## Notas

- `nix flake show --json` não avalia derivações pesadas — é relativamente rápido (1-5s)
- `nix eval` completo de `nixosConfiguration.config` pode ser muito lento; **não fazer** por padrão — usar apenas `nix flake show` para a task 04
- Parsing do JSON: usar `serde_json::Value` primeiro; tipar gradualmente conforme necessário
- Se `nix` não estiver no PATH, retornar erro 503 claro: "nix binary not found — is this running on NixOS?"
