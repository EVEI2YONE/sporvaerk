# Design — r66-plane-cursors

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `planeCursor(target, dragging, busy)` in `layout.ts`, beside `dragPlacement`/`turnPlacement` (the plane's own pure helpers) — the same shape as r46's `editCursor`: drag first, then busy, then the target, else `default` | reusing `editCursor` (its modes are the trace editor's; a second caller would bend its meaning) | vitest `planeCursor`: pocket `grab`, rotate/remove `pointer`, dragging `grabbing`, busy `default`, null target `default` |
| 2 | The target comes from `event.target` on the svg's `pointermove` (`closest('[data-plane-role]')`), the same markup a press hits; no separate hit test | a geometric hit test in JS (a second rule that could disagree with the DOM) | browser: cursor reads `grab` over the pocket, `pointer` over each handle, `default` off them |
| 3 | `busy` (the bin is generating) forces `default`: a press is ignored while busy, so the hand must not promise a drag | leaving the target's cursor (promises a gesture that does nothing) | browser: during a generating bin the pointer over the pocket reads `default` (hard to time; covered by the unit rule) |
| 4 | `pointerleave` on the svg clears the hover; the three CSS `cursor:` declarations (`.pocket`, `.rotate-handle`, `.remove-handle`) are removed so the svg's inline style is the one source | keeping the CSS as a fallback (a drag on the handle still shows `pointer` because CSS wins over a descendant's inherited value) | browser: after leaving the svg the plane reads `default`, re-entering the pocket reads `grab` |
| 5 | A drag still reads `grabbing` wherever the pointer is while dragging (the drag check is first) | letting the hover win (the pointer leaves the pocket during a drag and the cursor would flicker) | browser: mid-drag `grabbing`; after release back to the target |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layout` | see tasks |
