# Design — r12-ui-loop

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | The outline is set on a stored tool by its own endpoint (`POST /api/tools/{id}/outline`) | only accepting an outline at create time (a tool created bare could never get one; the demo seed would have no path) | `an_outline_attached_to_a_bare_tool_makes_it_bin_able`: 409 before, 200 + 4 points after, then a 2×1 watertight bin; 1-point outline 409 |
| 2 | The outline box and the bin panel are **two small forms**, the bin one posting the tool's bin with the options as a query | one combined form (the outline must be saved before the bin is built from it; two independent actions read better) | `ui/src/lib/outline.test.ts` 7 cases; `pnpm check` 0 errors |
| 3 | The UI shows the **headers** the API returned (volume, triangles, grid, watertight), never a computed guess | computing the volume client-side (that is a second implementation of the geometry) | the panel prints `formatBinInfo(...)` straight from the response |
| 4 | The 3D view is Threlte + three's `STLLoader`, fitted to the mesh's bounding box | a canvas renderer written by hand (the recorded decision is Threlte); a download-only UI (a volume number does not show a folded face) | `ui-build` bundle check; the live run renders the STL (`/tmp/mt` probe: 3 tools, 2×1 and 3×2 bins, watertight) |
| 5 | Fixtures are the **real legacy traces** (3 of them), scale factor applied, centred on the tool | synthetic rectangles only (a rectangle would prove nothing about a traced outline's smoothing) | `demo-seed` seeds 3 tools with 115/115/224 points; each builds a watertight bin (probing the running binary: 4204/4208/7668 triangles) |
| 6 | `nix run .#serve` forwards flags and always sets `--ui-dir` | an app hard-coding port 8787 and the DB path (a tester could not choose a throwaway db) | live probe: `nix run .#serve -- --port 8792 --db /tmp/sv/db.sqlite` listened on 8792 with the UI served |
| 7 | The fixtures are **one file**, in the UI (`samples.json`), read by both the create form and the seed script | a second copy under `tests/fixtures` (the copies drifted immediately: two names for the same data) | `grep` finds one `samples.json`; the seed reads it |

## Out of scope

Tracing; a hole/channel editor; partial bins, inserts, text labels, half-grid bases; foam and
tray outputs.
