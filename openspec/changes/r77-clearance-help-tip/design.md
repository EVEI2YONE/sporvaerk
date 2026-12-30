# Design — r77-clearance-help-tip

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Remove the clearance chips outright: markup, `CLEARANCE_PRESETS`, `activeClearancePreset`, the chip CSS and their tests | hiding them behind a flag (dead code) | `grep -rn "CLEARANCE_PRESETS\|activeClearancePreset\|clearance-preset"` in `ui/` is empty; browser: no `clearance-preset-*` node |
| 2 | Port the legacy `HelpTip` as it was: a `?` button (`aria-label` `About <label>`) with a `role="tooltip"` bubble always in the DOM, opacity 0 → 1 on `.help:hover` and `.help:focus-within` | a native `title` (invisible to keyboard and touch, no structure); a click-only popover | browser: focusing the `?` beside Clearance gives the tooltip opacity 1, blurring returns it to 0 |
| 3 | The tip is rendered in the label's header row, never inside the `<label>` | nesting the button in the label (a click would focus the field or toggle the switch) | browser: pressing the `?` beside Magnets leaves `magnets` checked |
| 4 | Tip text 12 px (`--text-xs`) instead of the legacy 11 px | 11 px (breaks the drawer's 12 px floor) | computed font size of `[role=tooltip]` is 12 px |
| 5 | One or two short sentences per parameter (≤ 120 characters), facts only: what it does and its cap | the legacy longer paragraphs | unit test: every hint ≤ 120 chars and ends in a full stop |
| 6 | The tooltip is `pointer-events: none`, 15rem wide, anchored above the `?` (the legacy) | hoverable tooltip (it would vanish crossing the gap) | screenshot |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | four `clearance-preset-*` buttons; labels carried only a `title` |
| After | browser | see tasks.md |
