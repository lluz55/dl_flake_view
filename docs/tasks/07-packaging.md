# Task 07 — Empacotamento Nix

**Status**: `pending`
**Depende de**: 01
**Bloqueia**: 06

## Objetivo

Criar `packages.default` no flake que produz o binário `nix_view` via `nix build`, incluindo assets de frontend embutidos.

## Itens

- [ ] `nix/package.nix` — derivação Rust:
  ```nix
  { rustPlatform, lib }:
  rustPlatform.buildRustPackage {
    pname = "nix_view";
    version = "0.1.0";
    src = lib.cleanSource ../.;
    cargoLock.lockFile = ../Cargo.lock;
    meta.description = "NixOS flake web dashboard";
  }
  ```
- [ ] Verificar que `include_str!("../../frontend/index.html")` funciona no contexto do `buildRustPackage` (src filtrado pelo `cleanSource`)
- [ ] `nix build` produz `result/bin/nix_view` funcional
- [ ] `nix run` executa diretamente o dashboard
- [ ] devShell inclui `cargo-watch` para reload automático em desenvolvimento:
  ```bash
  cargo watch -x run
  ```

## Critério de Conclusão

```bash
nix build
./result/bin/nix_view   # abre em :8177
```
Binário é self-contained (sem deps de runtime além de `nix` e `systemd` do host).

## Notas

- Se o frontend for embutido via `include_str!`/`include_bytes!`, não há necessidade de instalar assets separadamente
- Alternativa: usar `installPhase` para copiar frontend para `$out/share/nix_view/` e o binário lê do filesystem — mais flexível mas perde o self-contained
- **Recomendado**: embutir tudo no binário para simplicidade de deployment
