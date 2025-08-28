{ pkgs ? import <nixpkgs> { } }:

with pkgs;

mkShell {
  buildInputs = [
    # tools
    gcc
    pkg-config
    rustup
    # libraries
    alsa-lib
  ];
}
