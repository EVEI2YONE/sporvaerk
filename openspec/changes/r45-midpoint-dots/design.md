# Design — r45-midpoint-dots

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Restore the dots exactly as r43 drew them (`editHr * 0.62`, `--node-create` `#22c55e`, `pointer-events: none`, `editMidpoints = editMode === 'edit' ? midpoints(shownPoints) : []`) | a new dot style or size, a hover-only dot, a density cap (inventing a compromise is how the removal happened) | browser: 49 points → 49 `outline-midpoint-*`, fill `rgb(34, 197, 94)`, computed `pointer-events: none`, size ratio 0.62 |
| 2 | Restore `midpoints()` and its two tests from the pre-r44 file rather than retyping | writing a fresh implementation (needless drift from the code the spec described) | `edit.test.ts` `describe('midpoints')`: one midpoint per edge closing the ring; no mutation, `midpoints([])` → `[]` |
| 3 | A midpoint dot is a **target** in `pressTarget(points, at, vertexReach, edgeReach, dotReach)`: inside `dotReach` it inserts at that midpoint | dots as decoration only (measured: 37 of 49 dot centres sit inside the 16 px vertex reach at fit zoom, so a dot press grabbed the neighbouring vertex instead of inserting) | red tests: press 0.3 px off a midpoint → `{kind:'midpoint', index:0, at:{x:5,y:0}}`; a 2-unit edge at a vertex → `vertex`; with `dotReach` 0 → `vertex` |
| 4 | When a vertex and a dot are both in reach, **the nearer one wins** (`mDist < vDist`); a vertex still wins ties and wins outright with no `dotReach` | vertex always wins (dots unusable at fit zoom); dot always wins (vertices unreachable on short edges) | browser: press exactly on dot 48 (0.2 px from a vertex) → 49→50 inserted, one POST; press 6 px along the ring from vertex 0 → vertex moves 10 px, count 49→49 |
| 5 | `dotReach` is 8 CSS px via `imageLength`, and 0 outside Edit mode | a fixed mm reach (wrong at 422 % zoom); dots armed in Remove mode (red is that mode's only signal) | browser: Remove mode → 0 dots and `edit-mode-remove` pressed; Esc → 49 dots, `edit-mode-edit` pressed |
| 6 | On a dot the insert lands at the exact midpoint (`at: mDots[index]`), not the closest point on the segment | closest-point insert (a press 0.3 px off-centre would drag the point off the dot) | browser: press on dot 20 → new point at `dx 0, dy 0` from the dot, `POST /api/traces/47/outline`, 49→50, one undo back to 49 |
| 7 | r44's archive and its `REMOVED` delta stay as written; this change adds a requirement and modifies one | rewriting r44's archive to undo the removal (hides that the removal happened) | `openspec/changes/archive/2026-12-27-r44-one-edit-mode/` unchanged; r45 is its own change |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- edit` before the impl | 2 failed: `expected { kind: 'edge', … } to deeply equal { kind: 'midpoint', … }`, `expected 'vertex' to be 'midpoint'` |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **163 passed** (160 after the pure restore, +3 new); svelte-check 0 errors 0 warnings |
| Dots drawn | browser | 49 points / 49 dots, `rgb(34, 197, 94)`, `pointer-events: none`, 0.62 × vertex width |
| 37 of 49 blocked before the fix | browser measurement | dots 1, 2, 3, 5, 6 … within 0.8–1.2 px of a vertex on a 49-point ring at 132 % — why the dot target exists |
| Press a dot | browser | 49 → 50, new point at the dot (`dx 0, dy 0`), one `POST /api/traces/47/outline`, dots 50 |
| Undo | browser | one undo → 49 points, 49 dots |
| Dot 0.2 px from a vertex | browser | press on the dot → 49 → 50 inserted, one POST |
| Vertex still grabbable | browser | 6 px along the ring from vertex 0 → vertex moved 10 px, count 49 → 49 |
| Remove mode | browser | 0 dots, `edit-mode-remove` pressed; Esc → 49 dots, `edit-mode-edit` pressed |
