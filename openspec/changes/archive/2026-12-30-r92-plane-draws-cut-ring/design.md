# Design — r92-plane-draws-cut-ring

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The API reports the ring it cut; the plane draws that | offsetting the outline by the clearance in TS (a geometry rule in the UI, and it misses the trace smoothing) | live: drawn ring 132 points, area 6965.96 mm2 = the answer's 6965.89; neck 17.13 mm |
| 2 | `?rings=1` on the existing layout route answers JSON | a second route (duplicate validation) or rings in a header (size limit in dev) | api test: 200, `pockets[0].outer` 50 x 30 for a 40 x 20 outline at clearance 5 |
| 3 | The query takes `1` or `true` | a bare bool (axum's serde rejects `1` with 400) | first run: 400 Bad Request on `rings=1`; fixed by `Option<String>` + `wants_rings()` |
| 4 | Rings travel in the layout frame, so the plane draws them without re-placing them; a preview placement moves the ring with `ringAt` (turn about its bbox centre, then shift) | transforming the outline (what caused the bug) | vitest: `ringAt` shifts by the drag, turns 90 deg keeping the centre, is the ring itself when unmoved |
| 5 | The rings are fetched in parallel with the STL and both failures surface as the pane's error | a fallback to the outline on failure (a silent wrong drawing) | `request()` awaits `Promise.all` of `layoutBin` and `layoutRings` |
| 6 | The clamped channels from the answer are adopted into the board | drawing the user's unclamped centre (the cut is elsewhere) | `if (answer.channels.length === channels.length) channels = answer.channels` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser + API | outline neck 7.10 mm, cut floor 17.1 mm (bin 2x6, clearance 5) |
| After | see tasks.md | |
