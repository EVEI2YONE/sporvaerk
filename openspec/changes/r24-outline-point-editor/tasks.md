# Tasks — r24-outline-point-editor

- [x] 1.1 `ui/src/lib/edit.ts` (new): `movePoint` (index, target, optional clamp box),
  `insertPointOnEdge` (after the edge start vertex, wrapping), `deletePoint` (refuses below
  `MIN_OUTLINE_POINTS = 3`), `closestOnSegment`, `nearestEdge`, `vertexAt`; `edit.test.ts`
  with 12 cases (splice order, closing-edge wrap, clamp, 3-point floor, projections).
  prove: `nix develop -c pnpm test` in `ui/`.
- [x] 1.2 Store: `set_trace_points(id, outline)` writes the outline column only (level,
  model, symmetrize kept); NotFound on an unknown id; store test added.
  prove: `nix develop -c cargo test -p sporvaerk-store`.
- [x] 1.3 API: `POST /api/traces/{id}/outline { points }` — < 3 points, a non-finite
  coordinate or > 20 000 points → 409, unknown id → 404, stored ring is what `/to-tool`
  cuts; +2 API tests.
  prove: `nix develop -c cargo test -p sporvaerk-api`.
- [x] 1.4 UI: outline editor in the trace step's result view — "Edit outline points" toggle
  (`outline-edit-toggle`), Move / Add point / Remove point modes, Undo, Reset, Save outline
  (`edit-save`), a handle per vertex (`outline-point-{k}`), arrow-key nudge 0.5 mm (Shift 2),
  Delete/Backspace removal, Add-mode click on the nearest edge within the handle reach.
  Handles are 4.5 CSS px radius with a 1.2 px stroke via `imageLength`; add-mode handles
  pass the pointer through. `saveTraceOutline` in `api.ts`, `onoutline` in `App.svelte`,
  edits cleared on a new answer or a candidate change; ui-build grep for
  `Edit outline points`.
  prove: `pnpm test`, `pnpm check`, `nix build .#checks.x86_64-linux.ui-build`.
- [x] 1.5 Live check (script) on the owner's pliers photo: trace 189 pts → edited ring (one
  vertex moved, one point dropped) stored as 188 pts with level/model/symmetrize intact →
  `/to-tool` outline identical point for point → bin watertight 2×5; 2 points → 409;
  unknown id → 404.
  prove: `/tmp/r24_live_edit.sh` against the built binary.
- [x] 1.6 Live check (browser, built SPA at 1440×1000): traced 166 pts 1 hole; editor drew
  166 handles; drag moved only vertex 100; ArrowRight +0.5 mm, Shift+ArrowDown +2 mm; Add
  click on the ring inserted a point (166→167); Remove clicked one away; Undo restored;
  Save stored 167 pts in SQLite and the candidate line updated; smoothing 0.6 discarded the
  edit (146 pts); symmetry flip answered a 92-pt ring at 94 % and cleared Undo/Reset/Save.
  prove: browser script against `sporvaerk --ui-dir ui/dist`.
- [x] 1.7 `nix flake check --keep-going` green; change archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Edit rule | `pnpm test` (ui) | 64 passed, 6 files (+12 `edit.test.ts`) |
| UI types | `pnpm check` | 0 errors, 0 warnings |
| Store suite | `cargo test -p sporvaerk-store` | 18 passed (+1 `set_trace_points`) |
| API suite | `cargo test -p sporvaerk-api` | 32 passed (+2 outline routes) |
| Live, script | `/tmp/r24_live_edit.sh` on `PXL_20261223_140003606.jpg` (birefnet-v2-lite, 0.5) | trace 189 pts; edit 188 pts saved (level 0.5, model kept); tool ring == saved ring (point for point); bin watertight, grid 2x5; 2 pts → 409; id 9999 → 404 |
| Live, browser | built SPA, 1440×1000 | 166 handles; drag/nudge/add/remove/undo verified; save → 167 pts in the session; slider 0.6 → 146 pts (edit discarded); symmetry on → 92 pts, score 92–94 % |
| Gate | `nix flake check --keep-going` | see r24 archive commit |
