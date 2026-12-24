{ root, pkgs, ... }:
{
  pre-commit = {
    # `pre-commit run --all-files` runs inside `nix flake check`; a fixer hook there reports
    # modified files on a read-only store copy, so keep the tree formatted in the checkout.
    check.enable = true;

    settings = {
      # `root`, not `self`: git-hooks sets `fileset.toSource { root = src; … }`, and a store
      # path is string-like, which `toSource` refuses.
      src = root;

      # The classic runner: the module switches to `prek` when that package is pinned, and
      # prek's shims expect `prek install` while the installer still runs `pre-commit install`.
      package = pkgs.pre-commit;

      excludes = [ "flake.lock" ];

      hooks = {
        treefmt.enable = true;

        # Rust: the flake formats via treefmt; no second tool here.
        statix.enable = true;
        deadnix.enable = true;

        mixed-line-endings = {
          enable = true;
          args = [ "--fix=lf" ];
        };
        # A unified diff legitimately contains single-space empty context lines.
        trim-trailing-whitespace = {
          enable = true;
          excludes = [ "^patches/" ];
        };
        end-of-file-fixer.enable = true;
        check-merge-conflicts.enable = true;
        check-case-conflicts.enable = true;
        detect-private-keys.enable = true;
        check-added-large-files = {
          enable = true;
          args = [ "--maxkb=512" ];
        };
      };
    };
  };
}
