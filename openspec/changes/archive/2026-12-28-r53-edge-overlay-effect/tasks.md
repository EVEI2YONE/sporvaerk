# Tasks — r53-edge-overlay-effect

- [x] 1.1 Red: the two `recolorOverlay` tests in `ui/src/lib/viewer.test.ts`, written before the export exists.
  prove: `nix develop -c pnpm --dir ui test -- viewer` → 2 failed / 199 passed: `recolorOverlay is not a function`.
- [x] 1.2 `ui/src/lib/viewer.ts` — `recolorOverlay(lines, mode)`: sets the material's colour to `edgeColor(mode)` in place; the comment records the loop it prevents.
  prove: `nix develop -c pnpm --dir ui test` → 17 files, 201 passed.
- [x] 1.3 `ui/src/components/BinViewer.svelte` — the overlay rebuild `$effect` reads only `geometry` (mode via `untrack`), writes `overlay`; a second `$effect` reads `mode` + `overlay` and calls `recolorOverlay`. Neither reads the state it writes.
  prove: `pnpm check` → svelte-check 0 errors 0 warnings; dev-console: zero `effect_update_depth_exceeded`.
- [x] 1.4 Browser proof on dev (5173): toggle collapses/expands with the overlay's uuid and geometry uuid unchanged; one line overlay; Edges/Solid recolours the same overlay (`1e3d5c` ↔ `5ab4de`); regenerating at height 6 gives a new overlay uuid with extent z 46.4 (was 32.4) and one overlay; back at height 4 extent z 32.4 again.
  prove: browser transcript in Evidence.
- [x] 1.5 Browser proof on the built bundle (8787 after rebuild): drawer toggle blocks 0 ms (was 13 509 ms); no console errors.
  prove: browser transcript in Evidence.
- [x] 1.6 `nix/ui.nix` — the ui-tests PASS literal lists `recolorOverlay`; `ui/docs/design.md` names it.
  prove: grep `recolorOverlay` nix/ui.nix ui/docs/design.md.
- [x] 1.7 Change `r53-edge-overlay-effect`: validate, `nix fmt`, stage by name, gate, commit, archive, `validate --all --strict`.
  prove: `nix run .#openspec -- validate r53-edge-overlay-effect --strict`; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Root cause: effect loops | dev 5173, drawer toggle, console | `Uncaught Svelte error: effect_update_depth_exceeded` (repeated on every drawer open) |
| Root cause: where the time goes | dev 5173, profiler over one toggle | 83.2 % `EdgesGeometry` ← `edgeOverlay` ← `BinViewer.svelte:43` `$effect`; 10.9 % more inside `edgeOverlay`; 2.1 % `fromBufferAttribute`; 0.9 % `getNormal` |
| Symptom before | prod 8787, `drawer-toggle` click | click handler wall time 13 509 ms (12 895 ms with the tab hidden) |
| Red first | `nix develop -c pnpm --dir ui test -- viewer` | Test Files 1 failed / 16 passed; Tests 2 failed / 199 passed (the two `recolorOverlay` tests, `is not a function`) |
| Tests after | `nix develop -c pnpm --dir ui test` | 17 files, 201 passed |
| Types | `nix develop -c pnpm --dir ui check` | svelte-check 0 errors 0 warnings |
| Dev: toggle reuses overlay | 5173, toggle collapse then expand | `edgeUuid dd42e71d`, `edgeGeo d8a5fe98`, `edgeVerts 18204`, `edgeColor 1e3d5c` identical before / after collapse / after expand |
| Dev: mode recolours in place | 5173, `toggle-edges` twice | same `edgeUuid`/`edgeGeo`/verts; colour `5ab4de` in edges mode, `1e3d5c` in solid; mesh `5ab4de` ↔ `27272a` |
| Dev: mesh change rebuilds once | 5173, height 6 then Generate | new `edgeUuid 69e4e8f1`, extent z 46.4 equals mesh, one `LineSegments`; back at height 4 → new uuid, extent z 32.4 |
| Prod: toggle cost | 8787 rebuilt bundle, `drawer-toggle` click | 0 ms blocked (was 13 509 ms); 0 console errors |
| Gate | `nix flake check --keep-going` | `all checks passed!` (rebuilt ui, ui-tests, ui-build, openspec-validate, backend-smoke) |
| Archive | `nix run .#openspec -- archive r53-edge-overlay-effect --yes` | `+ 1 added`, `Totals: + 1, ~ 0, - 0`; archived as `2026-12-28-r53-edge-overlay-effect` |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 passed, 1 failed (14 items): spec/ui valid; the unrelated open change `r50-plumb-trace` (empty delta, present before this change) |
