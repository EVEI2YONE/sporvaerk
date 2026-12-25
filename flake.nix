{
  description = "sporvaerk — tool storage for a real tool collection";

  inputs = {
    # The nixpkgs-unstable channel archive: the same pin the phoenix workstation uses, so a
    # package version measured there is the version built here.
    nixpkgs.url = "https://nixos.org/channels/nixpkgs-unstable/nixexprs.tar.xz";

    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };

    # Rust builds: dependency artefacts and the workspace as two derivations, so an edit to our
    # crates rebuilds only our crates and everything else is substituted from a binary cache.
    # crane has no nixpkgs input of its own (it is given one as a `mkLib` argument), so no
    # `follows` here.
    crane.url = "github:ipetkov/crane";

    # Hygiene hooks.
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{
      flake-parts,
      ...
    }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      # One system, because one platform is targeted. A system this flake cannot build is a
      # promise it breaks; add others only with a gate that proves them.
      systems = [ "x86_64-linux" ];

      imports = [
        inputs.treefmt-nix.flakeModule
        inputs.git-hooks.flakeModule
      ];

      perSystem = {
        # `./.` is lexical HERE, and a `_module.args` value keeps its type. A path passed
        # through an `import` argument is coerced to a store path, which is string-like.
        _module.args.root = ./.;

        # `inputs'` in flake-parts is the *per-system* outputs of each input, so `mkLib` (a
        # top-level flake attribute) is only reachable through the input's outputs directly.
        _module.args.crane = inputs.crane;

        imports = [
          ./nix/rust.nix
          ./nix/openspec.nix
          ./nix/treefmt.nix
          ./nix/hooks.nix
          ./nix/devshell.nix
          ./nix/models.nix
          ./nix/backend.nix
          ./nix/ui.nix
          ./nix/checks.nix
        ];
      };
    };
}
