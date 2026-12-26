{
  pkgs ? import <nixpkgs> { },
}:
let
  ext = pkgs.stdenv.hostPlatform.extensions.sharedLibrary; # ".so" or ".dylib"
in
pkgs.rustPlatform.buildRustPackage rec {
  pname = "hex.el";
  version = "0.1.0";
  src = pkgs.lib.cleanSource ./.;
  cargoLock.lockFile = ./Cargo.lock;
  buildType = "debug";

  postInstall = "cp $out/lib/libhexel${ext} hexel${ext}";
}
