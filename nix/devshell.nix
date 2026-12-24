# The local development environment. With nix-direnv (enabled in the user's home config) the
# evaluated shell is cached under .direnv/, so re-entering this directory costs nothing.
{ pkgs, ... }:
{
  devShells.default = pkgs.mkShell {
    # Every tool is the flake's pin: nothing is installed into a profile.
    packages = [
      pkgs.rustc
      pkgs.cargo
      pkgs.clippy
      pkgs.rustfmt
      pkgs.cargo-nextest
      pkgs.openspec
      pkgs.statix
      pkgs.deadnix
      pkgs.jq
      pkgs.git
    ];

    # The cargo target lives beside the source (ignored by git), not in the store.
    env.CARGO_TARGET_DIR = "target";

    shellHook = ''
      # To stderr: `nix develop -c tool --json > out.json` must write JSON and nothing else.
      {
        echo "sporvaerk — rust $(rustc --version 2>/dev/null | cut -d' ' -f2), openspec $(openspec --version 2>/dev/null | head -1)"
        echo "  cargo test --locked              the backend suite"
        echo "  cargo clippy --all-targets       lints"
        echo "  cargo fmt --all                  format"
        echo "  nix fmt                          nix + rust format"
        echo "  nix flake check                  the gate"
        echo "  nix run .#openspec --            the spec CLI"
      } >&2
    '';
  };
}
