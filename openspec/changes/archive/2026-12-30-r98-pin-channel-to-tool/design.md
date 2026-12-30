# Design — r98-pin-channel-to-tool

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The pin is `pinned_to: Option<i64>` on `Cut` (serde default) | a parallel channel-pins list (a store column and a second source of truth) | api: `?rings=1` returns the carried channel with `pinned_to` kept |
| 2 | The pinned channel is carried by the rigid motion of the tool: turn about the tool's centre by the rotation delta, shift by the translation, add the delta to its own rotation | re-deriving the channel from a relative offset (the board stores absolute centres) | vitest: shift 8/10 mm carries; 90 deg puts the channel 74 mm to the left and its rotation at 90 |
| 3 | The tool is never moved by its channel | a bidirectional link | vitest: moving the channel leaves the tool's placement untouched (one-way by construction) |
| 4 | The UI carries on drag, nudge and on an answered placement (fit re-centres, the margin shifts) | carrying only on drag (a fit would leave the channel behind) | `request()` carries for every answered placement that changed |
| 5 | The API carries by the requested-to-resolved delta and frees a pin to a missing tool | the API ignoring the pin (a margin shift would break the link) | api: tool x 2 -> 28.75 carries the channel 12 -> 38.75; a pin to 999 comes back null |
| 6 | Removing a tool frees its channels instead of deleting them | deleting the channel with the tool | `removePlaced` clears `pinned_to` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | ui/api | no pin; the channel stayed put when the tool moved |
| After | see tasks.md | |
