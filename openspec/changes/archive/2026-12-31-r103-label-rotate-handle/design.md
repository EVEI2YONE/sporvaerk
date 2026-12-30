# Design — r103-label-rotate-handle

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | The handle sits in the label's own rotated group, `size * 1.3` above the anchor, scaled by `1/zoom` | a screen-space handle | it turns with the label |
| 2 | Its pointerdown stops propagation so the label's drag does not also start | a drag threshold | the label does not move while turning |
| 3 | Shift = 15 degree steps, Ctrl = another placement's or label's angle, free drag keeps `snapTurn`; a click is +90 | always free | mirrors the tool handle |
| 4 | The turn is posted through `onlabel` (the same save path as the drag) | a separate save | the board saves the new angle |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI | `pnpm check`; `pnpm test`; `pnpm build` | 0/0; 334 passed; built |
