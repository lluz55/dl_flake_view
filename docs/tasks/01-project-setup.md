# Task 01 — Setup do Projeto

**Status**: `pending`
**Depende de**: —
**Bloqueia**: 02, 06, 07

## Objetivo

Criar a estrutura base reproduzível: `flake.nix` com devShell Rust, Cargo workspace, e diretórios do projeto.

## Itens

- [ ] `flake.nix` com:
  - `inputs`: nixpkgs unstable, rust-overlay (ou fenix), flake-parts
  - `devShells.default`: toolchain Rust stable + clippy + rust-analyzer + cargo-watch
  - `packages.default`: placeholder vazio (será preenchido em task 07)
  - `nixosModules.default`: placeholder vazio (será preenchido em task 06)
- [ ] `Cargo.toml` (workspace root)
- [ ] `crates/nix_view/` com `Cargo.toml` e `src/main.rs` mínimo (hello world)
- [ ] `frontend/` com `index.html` placeholder
- [ ] `.gitignore` (target/, result, .direnv)
- [ ] `flake.lock` gerado com `nix flake lock`

## Critério de Conclusão

`nix develop` abre um shell com `cargo`, `rustc`, e `rust-analyzer` disponíveis.
`cargo build` compila sem erros.

## Notas

- Usar `fenix` ou `rust-overlay` para toolchain Rust declarativo no Nix — evitar depender do rustup dentro do devShell
- `flake-parts` facilita modularização futura (adicionar nixosModules sem poluir o arquivo principal)
