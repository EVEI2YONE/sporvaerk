# Design — r87-remove-cuts

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A channel gets a red remove handle on the plane at (right edge + 5, centre + 9) mm, below its reset handle, with the pockets' own `remove-handle` styling | only the drawer's remove button (the owner did not find it); a delete key (no focus target on a channel) | browser: `channel-remove-0` exists, pressing it drops the channel and the board rebuilds |
| 2 | Board and Tool open with the bin view (the r79-era default closed them) | a hint or badge on the closed summaries (still hides the buttons) | browser: on load `sec-board` and `sec-tool` have `open`, the channel rows and hole rows are in view |
| 3 | `onremovechannel(index)` prop on the plane, wired to the drawer's existing `removeChannel` | removing in the plane itself (the plane holds no board state) | browser: the channels summary drops by one and the API board carries the rest |
| 4 | Finger holes stay edited in the Tool group (now open) — they are not drawn on the plane | drawing them on the plane with their own handles (a separate feature) | browser: adding a notch shows its row with a remove button; removing it empties the list |
| 5 | The Finger holes block moves to the top of the Tool group (before the turn/straighten and thickness profile blocks) | leaving it last (with Board and Tool open the block sat 450 px below the fold) | browser: the Finger holes heading is 60 px below the fold instead of 454 px |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | Board and Tool closed on load; channels had no remove handle on the plane (only the drawer's button inside the closed group) |
| After | see tasks.md | |
