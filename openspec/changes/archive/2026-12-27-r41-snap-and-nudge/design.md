# Design — r41-snap-and-nudge

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Snap is a board-bar **Snap** select — Off / 1 mm / 5 mm (`SNAP_STEPS`), default Off — applied at the drop only | Snap on the drag preview (the preview must track the cursor 1:1 to feel right; Tracefinity snaps at drop too); always-on snapping (a free value must be reachable) | browser: Snap=5 mm + 37 px drag → posted `75, 85` (multiples of 5); Snap default `0` + drag → posted `67.84, 85.32` (free) |
| 2 | **Snap then clamp** — `snapAndClamp(p, grid, outline, insetMm, step)` = `clampPlacement(snapPlacement(p, step), …)`; the clamp has the last word at the wall, so a boundary value may sit off the step | Clamp then snap (a snap at the wall can push the pocket outside the keep-out) | test: a 40-wide tool at x 104 with 5 mm snap clamps to 103.4 (interior max), not 105; a 200-wide tool centres at 63 |
| 3 | Nudge steps are the r29 pair, lifted to `zoom.ts` as `NUDGE_MM = 0.5` / `NUDGE_MM_SHIFT = 2` and imported by both editors; `nudgePlacement(p, key, shift, grid, outline, insetMm)` reuses `nudgeDelta` for the y-down signs | A second pair of constants in layoutState (drift); 1/5 mm steps like the snap select (a second rule for the same keys) | tests: ArrowRight +0.5, Shift+ArrowRight +2, ArrowUp −0.5 in y; `TraceStep` still greens (vitest 148) |
| 4 | The focused pocket is the nudged tool: `startDrag` calls `focus()` on the pocket path, `onkeydown` sits on the path itself (so an input keeps its arrows with no guard needed), and the aria-label carries the centre in mm | `isTypingTarget` window handler (a window handler would also need the guard; the path-scoped keydown cannot fire from an input); a separate `selected` state + Escape (a second selection model beside the sidebar's selectedId) | browser: after a drag `document.activeElement` is `pocket-3`; aria-label `Move the placed tool at 75.0, 85.0 mm`; arrows in `#height-units` → 0 requests, value stays `4` |
| 5 | A nudge burst coalesces: `nudge(next)` updates the board at once and posts `request('keep')` 300 ms after the last key; every other action (place/add/remove/fit) calls `flushNudge()` first | Posting each key (a 150 ms bin build per repeat); a `fit` nudge (re-centres the group — the tool jumps) | browser: 5 quick ArrowLeft → **one** POST, x 67.84 → 65.34 (−2.5 mm) and the grid named; 20 Shift+ArrowLeft → one POST at 50.2 (interior min), no error |
| 6 | Adopted placements from `x-sporvaerk-placements` are never snapped — only user drops and nudges go through `snapAndClamp` | Snapping the answer (the API's fit centres to 4 dp on purpose; re-snapping in the UI would diverge from the cut) | code path: `request()` assigns `answered` verbatim; r40 adoption test unchanged and green |
| 7 | No Delete/Escape bindings in the plane; removal stays the red X only | Backspace deletes the focused pocket (a stray key deleting a pocket is worse than the click) | review of `LayoutPlane` key handler: only `nudgeKey` |
| 8 | Snap never affects the request shape: a snapped drop is still a `keep` (grid named), like any drag | A snap that re-fits (the tool would jump to centre) | browser: snapped drag posted `grid_x: 3, grid_y: 4` named |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layoutState` before the helpers | `snapValue … is not a function` (10 new tests failing) |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **148 passed**; svelte-check 0 errors 0 warnings |
| Snap 5 mm | browser, 37 px drag, `snap-step` = 5 | one POST `x_mm: 75, y_mm: 85`; aria-label `at 75.0, 85.0 mm`; focus `pocket-3` |
| Snap off | browser, default `0`, −10/+3 px drag | one POST `67.84, 85.32` (free) |
| Nudge | browser, ArrowRight ×1 on the focused pocket | one POST `x_mm: 75.8` (pushed to interior max 75.8 for a 95.2-wide tool); Shift+ArrowUp → `y_mm: 83` (−2) |
| Burst | browser, ArrowLeft ×5 | **one** POST `x_mm: 65.34` from 67.84 (−2.5 mm), grid named |
| Wall | browser, Shift+ArrowLeft ×20 | `at 50.2, 85.3 mm` (interior min), no error line |
| Input guard | browser, arrows in `#height-units` | 0 requests, field value `4` |
