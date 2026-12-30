# Design — r83-tool-turn-straighten

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The rule lives in `sporvaerk-core::plumb` as a frame turn (rotate about the bounding-box centre, then shift the turned box back on the origin) | rotating about the origin (a ring whose box is not centred drifts); letting the UI rotate the points (the UI holds no rule) | core tests: a quarter turn swaps a 100 x 20 bar to 20 x 100; a 7-degree turn leaves the box centre at 0,0 |
| 2 | Straighten is `plumb_rotation` (the same area-moment estimator the trace uses) applied as a frame turn; `None` when the angle is 0 | a second estimator (two rules for one thing); the minimum-area rectangle (a different answer from the trace's) | core test: a bar tilted 20 degrees turns by -20 and is plumb after; a square and a plumb bar have nothing to straighten |
| 3 | Finger holes turn with the outline: the centre turns and the hole's own `rotation` adds the angle | leaving the holes where they were (a notch drifts off the tool) | API test: a hole at (10, 0) after a 90-degree turn sits at (0, 10) |
| 4 | Two routes: `POST /api/tools/{id}/turn` answers the tool; `POST /api/tools/{id}/straighten` answers `{tool, turned_deg}` | one route with a mode flag (a nullable `deg` reads as two things) | API tests: straighten answers turned_deg -20 for a 20-degree bar, 0.0 the second time |
| 5 | A tool with no outline (fewer than three points) is a 409 on both routes | answering 200 with nothing done (silent) | API test: both routes answer CONFLICT on a bare tool |
| 6 | The UI keeps the API's number: the note is `alignedNote(turned_deg)` (the trace step's own wording) | computing the angle in the drawer (the UI holds no rule) | browser: Straighten on the Wera tool shows `long axis straightened by 0.8°` |
| 7 | The Turn field resets to 0 after a turn; the bin rebuilds with `request('keep')` | leaving the field at 90 (the next turn would stack) | browser: the field reads 0 after Turn; the 2D pocket shows the turned ring |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The Wera outline is 0.77 degrees off vertical | sqlite copy of the dev DB, area moments | principal axis 89.23 deg from +x, axis ratio 5.98; the shaft centreline slope 0.0134 (0.77 deg) |
| The trace already plumbs new traces | `POST /api/traces/40/smooth` at level 0.5 | `aligned_deg` 0.828 |
| Red (core) | `cargo test -p sporvaerk-core plumb` | `cannot find function frame_turn` (11 errors) |
| After | see tasks.md | |
