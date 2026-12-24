# The front end: Svelte 5 + Vite, built to static assets with pnpm from the flake's pin.
#
# Its own derivation so a UI edit rebuilds the assets and not the Rust binary. The pnpm
# dependencies are a separate fixed-output derivation (`fetchPnpmDeps`) hashed from the
# lockfile, so a source edit re-installs nothing.
{ pkgs, config, ... }:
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
    hash = "sha256-T+jA5gnp6LiczkVHNa6LNnnRSvF464XMAzcfxPwds4k=";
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

    # Seed a demo database through the API: three tools carrying the real traced outlines
    # shipped as fixtures (their points are millimetres in the tool's own frame).
    demo-seed = pkgs.writeShellApplication {
      name = "sporvaerk-demo-seed";
      runtimeInputs = [
        pkgs.curl
        pkgs.jq
      ];
      text = ''
        base="''${1:-http://127.0.0.1:8787}"
        for name in legacy-104x17 legacy-120x20 legacy-98x66; do
          pts=$(jq -c --arg n "$name" '[.[] | select(.name == $n)][0].points' ${../ui/src/lib/samples.json})
          if [ "$pts" = "null" ]; then echo "fixture $name missing" >&2; exit 1; fi
          curl -fsS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d "$(jq -nc --arg n "$name" --argjson p "$pts" '{name: $n, thickness_mm: 20, outline: $p}')" > /dev/null
          echo "seeded $name"
        done
        echo "done: $base has $(curl -fsS "$base/api/tools" | jq length) tools"
      '';
    };
  };

  apps.serve = {
    type = "app";
    program = toString (
      pkgs.writeShellScript "sporvaerk-serve" ''
        # Flags passed after `--` reach the binary; without them it listens on 8787 with a
        # database in the working directory. --ui-dir is always ours: this app is the UI.
        has_ui=0
        for a in "$@"; do
          [ "$a" = "--ui-dir" ] && has_ui=1
        done
        if [ "$has_ui" = 1 ]; then
          exec ${config.packages.backend}/bin/sporvaerk "$@"
        else
          exec ${config.packages.backend}/bin/sporvaerk "$@" --ui-dir ${ui}
        fi
      ''
    );
    meta.description = "sporvaerk with its UI: the binary, the built SPA and a SQLite file";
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
        echo "PASS vitest: parseStations, formatDepths, parseOutline, outlineBox, formatBinInfo" > $out/result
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
          grep -rq "Generate bin" ${ui}/assets/*.js
          grep -rq "/outline" ${ui}/assets/*.js
          echo "PASS ui bundle carries the app shell, the API URLs and the bin panel" > $out
    '';
  };
}
