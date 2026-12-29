# Design — r67-channel-depth

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `channelWithDepth(channel, depth)` beside `channelWithShape`/`channelWithSize` in `layoutState.ts`; `depth` is `number \| null` where null clears the override | a generic `channelWith` (over-broad); setting the field inline in the component (untestable purity) | vitest `channelWithDepth`: sets 10, clears with null, keeps x/y/shape |
| 2 | An empty depth field posts `depth_override: null` (the channel takes the bin cutout depth) | posting the bin depth (a stored override equal to the default) | browser: clear the field → the bin volume returns to the no-override value |
| 3 | The UI refuses a non-positive depth before posting (like the hole editor) and the API refuses it with 409 in **both** channel routes (`layout_bin`, `nest_bin`) | letting the geometry clamp to 5 mm (a silent wrong depth); UI-only check (direct API callers kept the bug) | api test `a_non_positive_channel_depth_is_refused`: `depth_override` 0 and -2 → 409 on `/api/bins/layout` and `/api/bins/nest`, the bin not built |
| 4 | The depth field shows only for channels, beside width/height (a channel row has the same fields as the hole row plus the depth) | a second shared editor component (two rows, small difference; the fields are named differently in each row) | browser: field present on the channel row with `data-testid="channel-depth"` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layoutState`; `cargo test -p sporvaerk-api a_non_positive_channel_depth` | see tasks |
