# Design — r88-remove-hover-highlight

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A `doomed` state set on the remove handle's `pointerenter`/`pointerleave`, and a `doomed` class on the target's path/rect | CSS `:has()` on the placed group (works for pockets, but a channel's remove handle is a sibling of the channel group, not a child) | browser: after `pointerenter` on `remove-5`, the pocket's computed stroke is the danger colour and fill is the danger tint; after `pointerleave`, back to the dotted accent |
| 2 | The same danger colour the handle turns (`var(--danger)`, the fill a 24% tint), dashes off | accent blue (reads as selection, not deletion); a red outline only (a 1 px dotted line at 55% stays hard to see) | browser: computed fill `rgba(255, 138, 128, 0.24)`, stroke `rgb(255, 138, 128)`, `stroke-dasharray: none` |
| 3 | Channels highlight only the hovered channel (keyed by index) | highlighting every channel (the press removes one) | browser: hovering `channel-remove-0` marks channel 0 only |
| 4 | Hover only, as asked | also marking on keyboard focus (a second trigger to keep in step) | browser: the highlight follows the pointer, clears on leave |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | `.remove-handle:hover` filled the handle; the pocket/channel outline unchanged |
| After | see tasks.md | |
