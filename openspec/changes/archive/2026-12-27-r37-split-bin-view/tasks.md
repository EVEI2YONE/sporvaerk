# Tasks — r37-split-bin-view

- [x] 1.1 Red: `geom` tests for `placed_pocket` (centred on the named centre; quarter turn swaps extents and keeps the centre; an off-centre placement cuts its prism there) — compile-failed before the rule existed.
  prove: `nix develop -c bash -lc 'cd backend && cargo test --locked -p sporvaerk-geom'` → 44 passed.
- [x] 1.2 `geom::bridge::placed_pocket` + re-export; red: api tests for `POST /api/bins/layout` (placed layout builds a bin; bad placement refused) → green.
  prove: `cargo test --locked -p sporvaerk-api` → 34 passed; whole suite api 34 / core 34 / geom 44 / store 18 / trace 22.
- [x] 1.3 Red: `ui/src/lib/layout.ts` + `layout.test.ts` (parseGrid, grid, centre, placedPoints, halfExtent, clamp, drag, turn).
  prove: `nix develop -c bash -lc 'cd ui && pnpm test'` → 12 files, 110 passed.
- [x] 1.4 `ui/src/lib/api.ts`: `Placement`, `layoutBin(grid, placements, opts)`; `LayoutPlane.svelte` (2D plane: floor, grid lines, pocket path, grip, rotate handle); `BinStep.svelte` split (`.split` two columns), `BinViewer` fills its pane; `App.svelte` props updated.
  prove: `pnpm check` → 0 errors 0 warnings; browser: `.split`, `layout-plane`, `layout-svg`, `viewer`, 1 pocket, 1 rotate handle.
- [x] 1.5 Live proof of drag and turn (real pointer events in the browser): one POST per drop, mesh and info line change, clamp keeps the outline on the floor.
  prove: drag → `494284.9 mm³, 13900 triangles`, `rotation_deg: 0`; turn → `530362.4 mm³, 13840 triangles`, `rotation_deg: 90`; clamped drag → `x_mm: 78.4`, `inside: true`.
- [x] 1.6 Change docs `r37-split-bin-view` (ADDED three requirements, REMOVED the create-tool bin-step requirement), prose under 500 chars.
  prove: `nix run .#openspec -- validate r37-split-bin-view --strict` → valid.
- [x] 1.7 Docs + nix: `docs/manual-testing.md` §2.3–2.4 and §4 (the split view, drag, rotate), `ui/docs/design.md` Shape (`layout.ts`, `LayoutPlane.svelte`), `nix/ui.nix` PASS literal adds `parseGrid` (`layout.test.ts` runs in ui-tests).
  prove: `nix flake check --keep-going` → all checks passed!
- [x] 1.8 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed!; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed; archive commit.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Placement rule | `cargo test --locked -p sporvaerk-geom` | 44 passed (`a_placed_tool_lands_centred_on_the_named_centre`, `a_quarter_turn_swaps_the_extents_and_keeps_the_centre`, `a_placed_tool_off_centre_cuts_a_bin_where_it_was_put`) |
| Layout route | `cargo test --locked -p sporvaerk-api` | 34 passed (`a_placed_layout_builds_a_bin_at_the_named_centres`, `a_bad_placement_is_refused`) |
| Backend suite | `cargo test --locked` | api 34, core 34, geom 44, store 18, trace 22 |
| Pure helpers | `pnpm test` | 12 files, 110 passed (layout 10) |
| Type check | `pnpm check` | svelte-check 0 errors 0 warnings |
| Split view | browser 1440×1000 | `.split` with `layout-plane` + `viewer`; 1 pocket path, 1 rotate handle; pocket 221 × 320 css px on a 3 × 4 grid |
| Drag | browser pointer events | one `POST /api/bins/layout` (`x_mm: 94.01`), info `494284.9 mm³, 13900 triangles` |
| Turn | browser pointer events | one POST (`rotation_deg: 90`), pocket bbox 221 × 320 → 320 × 221, info `530362.4 mm³, 13840 triangles` |
| Clamp | browser drag +400 px | posted `x_mm: 78.4`, outline inside the 126 × 168 floor (`inside: true`) |
| Timing | `curl` × 3 | single-tool bin 148 ms, nest 160 ms — a re-layout per drop is fine |
