# Task 06 — Módulo NixOS

**Status**: `pending`
**Depende de**: 01, 07 (para ter o pacote buildado)
**Bloqueia**: —

## Objetivo

Criar `nixosModules.default` que permite incluir `nix_view` em qualquer configuração NixOS com uma linha, como serviço systemd gerenciado.

## Itens

- [ ] `nix/module.nix` — módulo NixOS:
  ```nix
  { config, lib, pkgs, ... }:
  let cfg = config.services.nix_view; in {
    options.services.nix_view = {
      enable = lib.mkEnableOption "nix_view web dashboard";
      port = lib.mkOption { type = lib.types.port; default = 8177; };
      flakePath = lib.mkOption { type = lib.types.str; default = "/etc/nixos"; };
    };
    config = lib.mkIf cfg.enable {
      systemd.services.nix_view = {
        description = "nix_view web dashboard";
        wantedBy = [ "multi-user.target" ];
        after = [ "network.target" ];
        environment = {
          NIX_VIEW_PORT = toString cfg.port;
          NIX_VIEW_FLAKE = cfg.flakePath;
        };
        serviceConfig = {
          ExecStart = "${pkgs.nix_view}/bin/nix_view";
          DynamicUser = true;
          # Acesso ao D-Bus do systemd
          SupplementaryGroups = [ "systemd-journal" ];
        };
      };
      # Abrir porta no firewall se necessário
      networking.firewall.allowedTCPPorts = lib.mkIf cfg.openFirewall [ cfg.port ];
    };
  }
  ```
- [ ] Adicionar `openFirewall` option (default false)
- [ ] Expor em `flake.nix` como `nixosModules.default = import ./nix/module.nix`
- [ ] Testar em VM NixOS com `nixos-rebuild build-vm`

## Critério de Conclusão

Adicionar ao `configuration.nix`:
```nix
services.nix_view.enable = true;
```
E após `nixos-rebuild switch`, serviço está rodando e dashboard acessível em `:8177`.

## Notas

- `DynamicUser = true` cria usuário efêmero — verificar se D-Bus system bus é acessível assim
- Se precisar de acesso privilegiado ao D-Bus, pode ser necessário `User = "nix-view"` com usuário fixo + configuração polkit
- Testar com `nixos-rebuild build-vm --flake .#test` antes de commitar
