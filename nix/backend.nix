# The Rust backend package: the cargo workspace under backend/.
{
  craneLib,
  backendArgs,
  config,
  ortLib,
  ...
}:
let
  commonArgs = backendArgs;

  # The dependency artefacts. Hashed from Cargo.toml + Cargo.lock + the workspace layout, built
  # from a dummy source, so it changes only when a dependency changes.
  cargoArtifacts = craneLib.buildDepsOnly commonArgs;

  # The workspace itself: the binary that ships. Tests and lints are separate checks, each
  # cached on its own, so a source edit does not re-run them to produce the binary.
  backend = craneLib.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      doCheck = false;
      # The models directory is baked in as a compile-time default; SPORVAERK_MODELS still
      # overrides it at run time.
      env.SPORVAERK_MODELS_DEFAULT = config.packages.models;
      env.ORT_DYLIB_PATH = ortLib;
    }
  );
in
{
  packages = {
    inherit backend cargoArtifacts;
    default = backend;
  };

  apps.sporvaerk = {
    type = "app";
    program = "${backend}/bin/sporvaerk";
    meta.description = "sporvaerk backend: tool outlines, bins and their storage";
  };
}
