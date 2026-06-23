# Task 02 — Esqueleto do Backend (Axum)

**Status**: `pending`
**Depende de**: 01
**Bloqueia**: 03, 04, 05

## Objetivo

Backend HTTP mínimo funcional com Axum. Rotas definidas e respondendo JSON stub, pronto para integração real nas tasks seguintes.

## Itens

- [ ] Dependências `Cargo.toml`:
  - `axum`, `tokio` (full), `tower-http` (cors, trace), `serde`, `serde_json`
  - `anyhow`, `tracing`, `tracing-subscriber`
- [ ] `main.rs`: servidor Axum na porta `NIX_VIEW_PORT` (default 8177)
- [ ] Rotas stub:
  - `GET /` — serve `frontend/index.html` (arquivo estático embutido com `include_str!`)
  - `GET /api/services` — retorna `[]` (JSON array vazio)
  - `GET /api/flake` — retorna `{}` (JSON object vazio)
  - `GET /api/health` — retorna `{"status":"ok"}`
- [ ] Módulos separados: `src/api/mod.rs`, `src/api/services.rs`, `src/api/flake.rs`
- [ ] Logging de requests com `tower_http::trace::TraceLayer`
- [ ] CORS aberto em dev (para facilitar teste com browser local)

## Critério de Conclusão

`cargo run` sobe servidor; `curl localhost:8177/api/health` retorna `{"status":"ok"}`.
`curl localhost:8177/api/services` retorna `[]`.

## Estrutura de Resposta

```json
// GET /api/services
[
  {
    "name": "nginx",
    "description": "Nginx Web Server",
    "active_state": "active",
    "sub_state": "running",
    "load_state": "loaded"
  }
]

// GET /api/flake
{
  "path": "/etc/nixos",
  "inputs": ["nixpkgs", "home-manager"],
  "outputs": {
    "nixosConfigurations": ["hostname"],
    "packages": [],
    "devShells": ["default"]
  },
  "cached_at": "2026-06-21T18:00:00Z"
}
```
