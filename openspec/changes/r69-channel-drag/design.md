# Design — r69-channel-drag

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The UI computes a channel's footprint with the same rule as `Cut::half_extents` (radius for circle/cylinder/square; the rotated width × height otherwise, sides defaulting to 2r) | a UI-only approximation without rotation (a rotated rectangle's footprint would be wrong and the clamp would disagree with the API) | vitest `channelHalfExtent`: radius for circle, 20×6 for a 40×12 stadium at rotation 0, 6×20 at 90 |
| 2 | The UI clamp is the API's: region = interior inset grow by the channel half-extent (`lo = inset + half`, `hi = edge - inset - half`); `lo > hi` centres; the drop snaps then clamps (clamp last) | no UI clamp (the API would pull it back after posting — the channel jumps on the next response); clamping to the bin edges (a channel would breach the wall) | vitest `clampChannelCentre`: a centre in the wall is pulled to the keep-out, one inside is untouched, one bigger than the keep-out is centred; `snapAndClampChannel` with 5 mm: 73.2 -> 75.0 then clamped |
| 3 | A channel drag previews live like a tool drag (`dragPreview` state) and posts once on pointerup; arrow keys nudge the focused channel 0.5 / 2 mm on `keydown` | posting on every pointermove (a request per pixel) | browser: dragging the channel moves it and the bin volume follows once; an arrow key nudges 0.5 mm |
| 4 | The channel is drawn as its shape rectangle (a circle for a radius shape), the grip at its centre, `data-plane-role="channel"` so r66's cursor rule gives it `grab` | drawing the actual rounded/stadium outline (more geometry code for the same hit area) | browser: `channel-0` exists at the channel's centre and the cursor over it is `grab` |
| 5 | The channel list is a prop (`channels`) and changes emit `onchannel(next)`; the parent posts `request('keep')` and records one history entry | the plane owning channels (it has no API access; the parent owns the board) | browser: after a drop `PUT`/`POST /api/bins/layout` runs once and the volume changes; Undo restores the previous centre |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layout` / `layoutState` | see tasks |
