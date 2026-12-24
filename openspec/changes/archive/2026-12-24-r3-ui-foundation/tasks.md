# Tasks — r3-ui-foundation

- [x] 1.1 `ui/` scaffold: package.json, vite/tsconfig/svelte config, `.npmrc`, pnpm lockfile.
- [x] 1.2 `src/lib/api.ts` (listTools, createTool, setThicknessProfile) and
  `src/lib/stations.ts` (parseStations, formatDepths) + vitest tests.
- [x] 1.3 `App.svelte`, `ToolLibrary.svelte`, `ToolDetail.svelte`: list, create, edit stations,
  show the API's depths.
- [x] 1.4 `ui/README.md`, `ui/docs/design.md`.
- [x] 1.5 Backend: `--ui-dir` / `SPORVAERK_UI_DIR`, `router_with_ui`, SPA fallback, JSON 404
  for unknown API paths, traversal refused; `tokio` `fs` feature; api test (+1, 18 total).
- [x] 1.6 `nix/ui.nix`: `packages.ui`, `packages.ui-pnpm-deps`, `checks.ui-tests`,
  `checks.ui-build`; `flake.nix` imports it.
- [x] 1.7 `checks.backend-smoke` gains the UI-served stage; `nix fmt`; gate green.
- [x] 1.8 Red proof: disabling the SPA fallback fails the api test.
- [x] 1.9 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI builds in Nix | `nix build .#ui -L` | `dist/index.html`, `assets/index-shZsTWj8.js` 46.47 kB, 118 modules |
| Vitest | `nix build .#checks.x86_64-linux.ui-tests` | `PASS vitest: parseStations and formatDepths` (6 tests) |
| The bundle is this UI | `nix build .#checks.x86_64-linux.ui-build` | `PASS ui bundle carries the app shell and the API URLs` |
| Types | `pnpm check` | `svelte-check found 0 errors and 0 warnings` |
| The packaged binary serves the UI | `nix build .#checks.x86_64-linux.backend-smoke` | `… UI served with SPA fallback, JSON 404 for an unknown API path, text/html content type` |
| The SPA fallback test can fail | fallback branch replaced by `if false`, `cargo test` | `the_ui_is_served_with_an_spa_fallback_and_the_api_stays_json FAILED`; restored → 6 pass |
| Backend suite | `nix build .#checks.x86_64-linux.backend-tests` | 18 tests (6 core, 6 store, 6 api) |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` (11 checks, openspec 10/10) |
