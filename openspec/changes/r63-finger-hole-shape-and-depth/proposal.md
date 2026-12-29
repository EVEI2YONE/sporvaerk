# r63-finger-hole-shape-and-depth: a finger hole's shape and depth are editable

## Why

`Cut` carries `shape` (seven shapes), `width`/`height`, `corner_radius` and `depth_override`,
and the geometry already honours a per-cut `depth_override` (`cuts::resolve_depth`: cut
override > placement override > bin cutout depth, clamped to the bin). The editor added in
r60 shows only a shape label and radius-or-sides; the shape cannot be changed after the
notch is added, and a hole cannot be made shallower or deeper than the pocket. The r60
proposal recorded this as "out of scope: per-hole shape/width/depth editing in the UI — its
own change" (D34). This is that change.

## What Changes

- `ui/src/lib/holeShape.ts`: `HoleShape` (the seven `Cut` shapes), `HOLE_SHAPES`, and
  `cutWithShape(cut, shape)` — switching keeps the footprint where the shape family allows
  (radius shapes keep the radius, extent shapes take width/height or fall back to `2*radius`,
  a stadium's corner radius is its short side, a square's is 0, a circle's is the radius).
- `ui/src/components/BinStep.svelte`: each hole row gains a shape `<select>` and a
  **Depth (mm)** field, both posting through `POST /api/tools/{id}/finger-holes` and
  regenerating the bin. An empty depth clears the override (the hole takes the pocket depth).
- `backend/crates/api/src/lib.rs`: `set_finger_holes` refuses a non-positive or non-finite
  `depth_override` with 409, like width and height.
- Spec delta (ui): the finger-holes requirement's fields sentence names the shape select and
  the depth field; scenarios added for both.
- Spec delta (backend): the finger-holes route requirement refuses a non-positive depth.
- `docs/manual-testing.md` §7: the finger-hole line drops "no depth-per-hole field yet".

## Out of scope

- A dragged hole on the tool (coordinates are still set by the notch rule / API).
- Automatic notch search in a traced outline (D34, separate).
- Channel shape variety in the UI (r64) and channel dragging (D34).
