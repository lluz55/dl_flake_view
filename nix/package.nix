{ lib, rustPlatform, pkg-config, dbus }:

rustPlatform.buildRustPackage {
  pname = "nix_view";
  version = "0.1.0";

  src = lib.cleanSource ../.;
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [ pkg-config ];
  buildInputs = [ dbus ];

  meta = {
    description = "NixOS services web dashboard";
    homepage = "https://github.com/lluz/nix_view";
    license = lib.licenses.mit;
    mainProgram = "nix_view";
  };
}
