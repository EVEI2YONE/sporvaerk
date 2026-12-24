# The front end: Svelte 5 + Vite, built to static assets with pnpm from the flake's pin.
#
# Its own derivation so a UI edit rebuilds the assets and not the Rust binary. The pnpm
# dependencies are a separate fixed-output derivation (`fetchPnpmDeps`) hashed from the
# lockfile, so a source edit re-installs nothing.
{ pkgs, ... }:
let
  version = "0.1.0";

  # Only what the pnpm build reads.
  src = pkgs.lib.fileset.toSource {
    root = ../ui;
    fileset = pkgs.lib.fileset.unions [
      ../ui/package.json
      ../ui/pnpm-lock.yaml
      ../ui/index.html
      ../ui/tsconfig.json
      ../ui/svelte.config.js
      ../ui/vite.config.ts
      ../ui/.npmrc
      ../ui/src
    ];
  };

  # The installed dependency tree: hashed from the lockfile, built once and substituted.
  pnpmDeps = pkgs.fetchPnpmDeps {
    pname = "sporvaerk-ui";
    inherit version src;
    pnpm = pkgs.pnpm_10;
    fetcherVersion = 4;
    hash = "sha256-h94uC+PfRGc4t/0vIAEiDOZK3tEaIX3CGA3ZXs0qSBA=";
  };

  ui = pkgs.stdenv.mkDerivation {
    pname = "sporvaerk-ui";
    inherit version src;

    nativeBuildInputs = [
      pkgs.nodejs_24
      pkgs.pnpmConfigHook
      pkgs.pnpm_10
    ];

    inherit pnpmDeps;

    # pnpm 10 would fetch the packageManager version from the registry inside the sandbox;
    # .npmrc sets manage-package-manager-versions=false, and HOME must be writable.
    env = {
      HOME = "/build/home";
      npm_config_manage_package_manager_versions = "false";
    };

    buildPhase = ''
      runHook preBuild
      pnpm run build
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      mkdir -p $out
      cp -r dist/. $out/
      runHook postInstall
    '';
  };
in
{
  packages = {
    inherit ui;
    ui-pnpm-deps = pnpmDeps;
  };

  checks = {
    # The pure logic: stations parsing and depth formatting (vitest, node environment).
    ui-tests = pkgs.stdenv.mkDerivation {
      pname = "sporvaerk-ui-tests";
      inherit version src;

      nativeBuildInputs = [
        pkgs.nodejs_24
        pkgs.pnpmConfigHook
        pkgs.pnpm_10
      ];

      inherit pnpmDeps;

      env = {
        HOME = "/build/home";
        npm_config_manage_package_manager_versions = "false";
      };

      buildPhase = ''
        runHook preBuild
        pnpm test
        runHook postBuild
      '';

      installPhase = ''
        mkdir -p $out
        echo "PASS vitest: parseStations and formatDepths" > $out/result
      '';
    };

    # The static build contains the app shell and the two screens; the strings prove the
    # bundle is this UI and not an empty placeholder.
    ui-build = pkgs.runCommand "ui-build" { } ''
          test -f ${ui}/index.html
          test -d ${ui}/assets
          grep -rq "sporvaerk" ${ui}/assets/*.js
      grep -q "<title>sporvaerk</title>" ${ui}/index.html
          grep -rq "/api/tools" ${ui}/assets/*.js
          echo "PASS ui bundle carries the app shell and the API URLs" > $out
    '';
  };
}
