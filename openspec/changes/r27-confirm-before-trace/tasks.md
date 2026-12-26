# Tasks — r27-confirm-before-trace

- [x] 1.1 `ui/src/App.svelte` `onfile` uploads only: it posts the photo, sets `uploaded` and
  `session`, and opens the trace step (`step = 'trace'`); it no longer posts `/sheet` or
  `/trace`. The stage machine state is removed.
  prove: browser check on the built SPA — dropping the pliers photo posts `POST /api/traces`
  only, the Scale & trace step opens on `Paper corners` with 4 corner handles, no
  `trace-status` yet.
- [x] 1.2 `ui/src/components/HomeStep.svelte`: the lead copy no longer promises automatic
  scale + trace; the stage strip (`STAGES`, `stageIndex`, `stage` prop) and its CSS are
  removed.
  prove: `nix develop -c bash -lc 'cd ui && pnpm run check && pnpm test'` → svelte-check clean,
  vitest passes.
- [x] 1.3 `ui/src/lib/home.ts`: `Stage`, `STAGES`, `stageIndex`, `uploadPath` removed;
  `home.test.ts` drops the stage-machine and `uploadPath` tests.
  prove: `pnpm test` → home.test.ts passes without the removed imports.
- [x] 1.4 Confirm still starts the trace: clicking `Apply paper scale` posts `/sheet` then
  `/trace` and shows the traced result (existing `onsheet` → `ontrace` path, unchanged).
  prove: browser check — clicking Apply paper scale shows `trace-status` and the result view.
- [x] 1.5 `nix/ui.nix`: the ui-tests PASS line drops `stageIndex` and `uploadPath`.
  prove: `nix flake check --keep-going` → all checks passed!.
- [x] 1.6 Archive + commit.
  prove: `nix run .#openspec -- archive r27-confirm-before-trace --yes`, `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Spec delta validates | `nix run .#openspec -- validate r27-confirm-before-trace --strict` | `Change 'r27-confirm-before-trace' is valid` |
| UI unit tests + check | `nix develop -c bash -lc 'cd ui && pnpm run check && pnpm test'` | svelte-check 0 errors 0 warnings; vitest 7 files, 70 passed |
| Drop posts only the photo | browser check on the hot-reload app, fetch spy | only `/api/traces POST`; step hint `set the scale`; `Not scaled yet`; no `trace-status` |
| Confirm starts the trace | click `Apply paper scale` | `/api/traces/4/sheet POST`, `/api/traces/4/trace POST`; `birefnet-v2 · 1 candidate · 8.2 s`; 56.6 × 198.2 mm, 96 pts |
| Gate | `nix flake check --keep-going` | all checks passed! (ui-build, ui-tests, backend-smoke, openspec-validate) |
