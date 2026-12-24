# The Rust build plumbing shared by the package and its checks.
#
# crane gives two derivations: `cargoArtifacts` (the dependencies, hashed from Cargo.toml +
# Cargo.lock + the workspace layout) and everything built on top of it. A source edit
# rebuilds only our crates; a dependency edit changes the artifacts hash and the binary cache
# substitutes the rest. `mkLib pkgs` uses this flake's nixpkgs pin, so rustc/cargo are the
# pinned 1.99.0 and no fenix or overlay is needed.
{ pkgs, crane, ... }:
let
  craneLib = crane.mkLib pkgs;

  # Only what a cargo build reads. A docs edit or a stray file must not invalidate the
  # dependency derivation, and a dependency change must not rebuild docs.
  src = pkgs.lib.fileset.toSource {
    root = ../backend;
    fileset = pkgs.lib.fileset.unions [
      ../backend/Cargo.toml
      ../backend/Cargo.lock
      ../backend/crates
    ];
  };
in
{
  _module.args.craneLib = craneLib;
  _module.args.backendArgs = {
    inherit src;
    strictDeps = true;
    pname = "sporvaerk";
    version = "0.1.0";
    # rusqlite bundles sqlite3 through cc, so no system sqlite is linked.
    nativeBuildInputs = [ pkgs.pkg-config ];
  };
}
