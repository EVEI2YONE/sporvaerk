# Design — r82-plane-focus-ring

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Suppress the UA focus ring with `outline: none` on `:focus` for the pocket, channel and the three handle groups | removing `tabindex` (keyboard users lose the arrow-key nudge and Enter); leaving it (the 12 px box stays) | browser: after forcing `:focus-visible`, computed `outline-style` is `none` on the pocket |
| 2 | Keyboard focus reads through the element's own outline: pocket full accent dotted, channel full amber dotted, handle ring 2.5 px | a 2 px accent box (the same box again) | browser: forced `:focus-visible` gives `stroke: rgb(59, 158, 206)` on the pocket, `2.5px` on a handle ring |
| 3 | The ring is drawn in user units, so it scales with the pane (3 mm = 12 px at 4 px/mm) — `outline: none` is the only fix that holds at any size | a smaller outline width (still a box, still in mm) | browser at 3440 wide: no box either |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | user screenshot, pixel scan | 12-13 px `#101010` rounded box around the pocket's bbox; disappears on blur |
| Before | browser | focused pocket `outline-style: none` without `:focus-visible`; Chrome's `:focus-visible` outline is `auto 3px`, colour `#101010` in user units |
| After | browser | see tasks.md |
