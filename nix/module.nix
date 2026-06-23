{ config, lib, pkgs, ... }:

let
  cfg = config.services.nix_view;
in
{
  options.services.nix_view = {
    enable = lib.mkEnableOption "nix_view web dashboard";

    port = lib.mkOption {
      type = lib.types.port;
      default = 8177;
      description = "Port the dashboard listens on.";
    };

    flakePath = lib.mkOption {
      type = lib.types.str;
      default = "/etc/nixos";
      description = "Path to the NixOS flake directory to introspect.";
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Open the dashboard port in the firewall.";
    };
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
        Restart = "on-failure";
        RestartSec = "5s";
        # Allow reading system D-Bus (systemd unit info)
        SupplementaryGroups = [ "systemd-journal" ];
      };
    };

    networking.firewall.allowedTCPPorts = lib.mkIf cfg.openFirewall [ cfg.port ];
  };
}
