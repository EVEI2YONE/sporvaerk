# r43 — the board is stored: load on open, autosave on change

## Why

r42 gave the backend a `bins` table and `GET|POST /api/bins` plus `GET|PUT|DELETE /api/bins/{id}`.
Nothing in the UI called them: a reload, a second tab or a tool switch re-seeded the board from
scratch, so the arrangement a user built was lost. This round wires the plane to that store.

## What Changes

- **Load on open**: selecting a stored tool asks `GET /api/bins?tool_id={id}`. With a row, the
  plane adopts its grid, placements and options and rebuilds the mesh with the grid named. With
  none, the board starts fresh with that tool alone (the previous behaviour). Nothing is written
  on load — a row appears only when the user changes something.
- **Behaviour change**: selecting another tool now **opens that tool's stored bin** instead of
  adding it to the current board. Adding is explicit through `+ <name>` on the board bar.
- **Autosave**: a committed board change is written about 400 ms after it lands —
  `POST /api/bins` the first time, `PUT /api/bins/{id}` the same row afterwards. The board bar
  reports `· saving…`, `· saved` or `· not saved`. A board identical to the stored row is not
  written again (placements compared within 0.01 mm — the API answers four decimals).
- **Delete when empty**: removing the last tool deletes the stored bin (the API refuses a bin
  with no placements), as does the new **New bin** button.
- **Client**: `listBins`, `createBin`, `updateBin`, `deleteBin` in `api.ts`; pure
  `samePlacements`, `sameBoard`, `binBody`, `BoardSnapshot` in `layoutState.ts`.

## Out of scope

- Naming a bin, or choosing between several bins for one tool (the UI opens the first row).
- `New bin` starting a new board for the same tool without reopening it (it clears the board;
  selecting the tool again seeds a fresh one).
- A `POST /api/bins/{id}/stl` route — the UI replays a stored row through `/api/bins/layout`.
