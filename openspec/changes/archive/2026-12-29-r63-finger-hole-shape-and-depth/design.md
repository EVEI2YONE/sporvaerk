# Design — r63-finger-hole-shape-and-depth

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `cutWithShape(cut, shape)` in `holeShape.ts` keeps the footprint where the family allows: radius shapes (circle, cylinder, square) keep `radius`; extent shapes (stadium, rectangle, rounded_square, filleted_rectangle) take width/height, falling back to `2*radius`; `corner_radius` becomes the radius for a circle, 0 for square, the short side's half for a stadium and `null` otherwise | recomputing width/height from the new shape (loses the user's typed sides); a separate per-shape object | vitest `cutWithShape`: stadium->circle keeps 44/26 as 12/12 radius fallback? no: circle keeps radius 6, width/height null; circle->stadium: width = height = 2r |
| 2 | Depth is a per-hole `depth_override`, cleared by an empty field; 0 or negative is refused in the UI before posting (like radius) and by the API (409) for direct callers | a depth per tool (one depth for all holes); clamping silently | api test `a_non_positive_hole_depth_is_refused` -> 409; browser: depth 10 on a 20 mm pocket cuts a shallower hole (volume smaller than pocket-only, larger than depth 20) |
| 3 | The shape `<select>` lists the seven `Cut` shapes from `HoleShape`; the row's field set re-derives from the chosen shape (`sizedByRadius`) | showing every field always (a radius that changes nothing) | vitest `HOLE_SHAPES` is the seven names; browser: choosing circle hides width/height, choosing rectangle shows them |
| 4 | The depth field reads `depth_override ?? ''` and posts `depth_override: null` when cleared | posting the pocket depth (a stored override that equals the default) | api test: a hole with `depth_override: 10` round-trips; clearing sets null |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- holeShape` / `cargo test -p sporvaerk-api a_non_positive_hole_depth_is_refused` | see tasks |
