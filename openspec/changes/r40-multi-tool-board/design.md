# Design — r40-multi-tool-board

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Board state moves to a pure module `ui/src/lib/layoutState.ts` (`upsertPlacement`, `removePlacement`, `seedPlacement`, `addPlacement`, `gridFor`, `modeFor`) — the component cannot be reached from vitest (node env) | Logic inline in `BinStep` (untestable); a Svelte store (new machinery for a list) | `layoutState.test.ts` 15 tests; vitest 14 files / 137 passed |
| 2 | **Fit vs keep**: add, remove and Fit grid omit `grid_x`/`grid_y` (API fits + centres the group); a drag names the current grid (placements honoured as sent); a quarter turn fits | Fit on every drop (re-centres the group under the pointer — the tool bounces); keep on a turn (a 95×138 pocket turned 90° is 138 wide and no longer fits a 126 mm bin — measured: drawn at x −5.8) | Tests `gridFor`/`modeFor`; browser: drag posted grid `3x5` named, turn posted **no** grid and the plane grew to 4×5 (168×210) with both pockets inside the 2.6 inset |
| 3 | Adding a tool places it just right of the group **unclamped**; the fit that follows grows the grid | Clamping to the old grid (measured: tool 4 clamped to x 94.63, overlapping tool 3 in the 3-wide bin) | Test pins `addPlacement` → 108 on the 126 grid; browser: tool 4 at x 144.37, grid 4×5, `overlap: false` |
| 4 | After every answer adopt `x-sporvaerk-placements` and `x-sporvaerk-grid`; a request sequence number drops a stale answer | Keeping the posted placements (the fit's centring shift would be invisible); trusting arrival order | Browser: add → answered placements `63,84` / `144.37,84` drawn as such; code path `if (mine !== seq) revoke and return` |
| 5 | The plane clamps with `parseInset(binResult.inset)` (0 until an answer arrives) and draws the dashed interior keep-out; handles hug the tool's own **bounding box** right edge at 25 % / 75 % height, not the circumradius | Circumradius handles (measured: the pliers' remove X landed next to the other tool); no keep-out drawn (the clamp would be invisible) | Browser: `rotate-3` cx 657 vs pocket edge 647, `remove-4` cx 772 vs edge 763; dashed `keepout` rect present |
| 6 | An empty board posts nothing (the API refuses an empty list) and shows the placeholder; a tool already on the board is not added twice | Posting `[]` (409); a second placement per tool (breaks the `{#each (tool_id)}` key) | Browser: removing the last tool → `lastReqs: []`, info gone, placeholder shown; unit: `addPlacement` of a placed tool returns the same list |
| 7 | `layoutBin(grid: {…} | null, …)` omits the fields when null; `App` passes `tools` to `BinStep` | A separate `fitBin` client function (a second call shape for the same route) | svelte-check 0/0; vitest 137; live POST bodies in the browser transcript |
| 8 | Handles: `onremove` prop and a red X at the right edge below the blue quarter-turn circle; the dashed arm lines removed (the handles sit beside the pocket now) | Keeping the arms (they crossed the neighbouring tool at 5 mm gap) | Screenshot after re-anchor: one blue circle + one red X per tool, adjacent to its own outline |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layoutState` before the module | `Cannot find module './layoutState'`, 122 old tests still pass |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **137 passed**; svelte-check 0 errors 0 warnings |
| Open on one tool | browser 1440×1000 | 1 pocket, `487233.3 mm³, 13940 triangles in a 3x4 grid`, board bar `1 tool on the board + tool 2 + tool 3 Fit grid` |
| Add second tool | browser | one POST with **no** `grid_x`/`grid_y`; grid 3×4 → **4×5** (168×210); pockets 5.1..100.3 and 105.3..162.9 (`overlap: false`); `774833.4 mm³, 22956 triangles in a 4x5 grid` |
| Drag keeps | browser | one POST with `grid_x: 3, grid_y: 5`; only the dragged tool moved (x 9→28.2; the other pocket untouched) |
| Turn fits | browser | one POST with no grid; `rotation_deg: 90`; grid 4×5; both pockets `inside: true` (≥ 2.6 mm from the floor) |
| Remove | browser | one fit POST → single tool, grid 4×3; removing the last → no POST, mesh cleared, placeholder |
| Handles | browser | `rotate-3` cx 657 (edge 647), `remove-3` cy 635; `rotate-4` cx 772 (edge 763), `remove-4` cy 664 |
