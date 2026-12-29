# Design — r61-channels-through-layout

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Channels are stored on the bin row as a JSON `Cut` array (migration 11 → 12), the same shape the API reads | a separate `channels` table (a 1:1 child row for a blob, as D25 rejected for outlines) | api test `a_stored_bin_keeps_its_channels`: create with one channel, GET returns it, replace with two, GET returns two |
| 2 | `layout_bin` clamps each channel centre into the wall keep-out with the same `channel_centre_bounds`/`clamp_channel_centre` the nest route uses | trusting the caller's centre (a channel in the wall would breach the wall) | api test `a_channel_centre_is_clamped_into_the_keep_out`: a channel centred on the wall edge moves inside and the bin stays watertight |
| 3 | The UI adds a **stadium scoop** (radius 6, width 40, height 12, at the bin's centre) and lets the user edit shape fields; the centre is clamped by the API | a drag handle on the plane (clamped anyway; bigger surface) | vitest `channelAtBinCentre` + drawer proof: add → volume drops; remove → volume returns |
| 4 | The drawer's Board group carries the channel list (a channel belongs to the board, not to a tool — like the nest route says) | the Tool group (wrong owner: one channel spans several pockets) | browser proof: the row appears in Board, the summary reads the count |
| 5 | No spec split for the summary helper: it lives in `layoutState.ts` with `boardSummary` | a new module for one function | vitest only the exported helper |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `cargo test -p sporvaerk-api a_stored_bin_keeps_its_channels` / `pnpm test -- channels` | see tasks |
