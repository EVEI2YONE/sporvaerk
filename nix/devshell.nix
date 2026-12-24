# The local development environment. With nix-direnv (enabled in the user's home config) the
# evaluated shell is cached under .direnv/, so re-entering this directory costs nothing.
{ pkgs, ... }:
let
  # The banner is a script invoked as ONE command word, not inline hook text: nix-direnv
  # sources `shellHook` into whichever shell entered the directory, and the bash braced group
  # `{ …; } >&2` is a syntax error in fish. A single command is valid in bash, zsh, fish and
  # POSIX sh alike, and the script itself writes to stderr only.
  banner = pkgs.writeShellApplication {
    name = "sporvaerk-banner";
    runtimeInputs = [ pkgs.coreutils ];
    text = ''
      # stderr only: `nix develop -c tool --json > out.json` must write JSON and nothing else.
      rust=$(rustc --version 2>/dev/null | cut -d' ' -f2 || true)
      spec=$(openspec --version 2>/dev/null | head -n 1 || true)
      {
        echo "sporvaerk — rust ''${rust:-missing}, openspec ''${spec:-missing}"
        echo "  cargo test --locked              the backend suite"
        echo "  cargo clippy --all-targets       lints"
        echo "  cargo fmt --all                  format"
        echo "  nix fmt                          nix + rust format"
        echo "  nix flake check                  the gate"
        echo "  nix run .#openspec --            the spec CLI"
      } >&2
    '';
  };
in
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
      pkgs.nodejs_24
      pkgs.pnpm_10
      pkgs.statix
      pkgs.deadnix
      pkgs.jq
      pkgs.git
    ];

    # The cargo target lives beside the source (ignored by git), not in the store.
    env.CARGO_TARGET_DIR = "target";

    # `|| true`: a missing tool must not stop a shell from entering the directory.
    shellHook = ''
      ${banner}/bin/sporvaerk-banner || true
    '';
  };
}
