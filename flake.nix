{
  description = "nix_view — NixOS services dashboard";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" "aarch64-linux" ];

      perSystem = { pkgs, inputs', self', ... }: {
        packages.default = pkgs.callPackage ./nix/package.nix { };

        apps.default = {
          type = "app";
          program = "${self'.packages.default}/bin/nix_view";
        };

        # nix run .#serve — launches the dashboard, NIX_VIEW_FLAKE defaults to /etc/nixos
        apps.serve = {
          type = "app";
          program = toString (pkgs.writeShellScript "nix_view-serve" ''
            export NIX_VIEW_FLAKE=''${NIX_VIEW_FLAKE:-$(pwd)}
            export NIX_VIEW_PORT=''${NIX_VIEW_PORT:-8177}
            echo "nix_view → http://127.0.0.1:$NIX_VIEW_PORT  (flake: $NIX_VIEW_FLAKE)"
            exec ${self'.packages.default}/bin/nix_view "$@"
          '');
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            inputs'.fenix.packages.stable.toolchain
            cargo-watch
            pkg-config
            dbus
          ];
        };
      };

      flake.nixosModules.default = import ./nix/module.nix;
    };
}
