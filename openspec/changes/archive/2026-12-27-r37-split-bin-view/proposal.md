# r37 — a 2D layout beside the 3D view: tool placement is a server-side rule

## Why

The bin view is a 3D viewer with a form: once the bin is generated the tool sits where the
auto-placer put it, and there is nothing to move. The owner wants the view split in two — a 2D
plane you can rearrange, and the generated 3D solid beside it — the way the Python app and
Tracefinity's bin editor work. That means a tool's position in the bin is an input, not a
result: the UI must send it, and the backend must honour it, because the UI is not allowed to
own a placement rule (it cannot shift pocket geometry itself — the wall inset, the fit
clearance and the grid are `sporvaerk-core` rules).

## What Changes

- **A placed layout on the API**: `POST /api/bins/layout` takes the bin options plus a list of
  placements `{ tool_id, x_mm, y_mm, rotation_deg, depth_mm? }`, where `x_mm, y_mm` is the
  centre of the tool's pocket (clearance-grown) bounding box in the bin's layout frame at the
  placed quarter turn. The rule is in core: `placed_pocket` centres the rotated, clearance-grown
  pocket on `(x, y)` and builds the `Pocket`; the handler refuses a tool with no outline, a
  rotation that is not a whole quarter turn, a grid that is not positive or does not fit, and
  returns the STL with the grid and the rotation per tool in the headers (the same
  `x-sporvaerk-grid` / `x-sporvaerk-rotations` the nest route already sends).
- **`place_bin`**: one function turning `(tool, rotation, centre)` into a `Pocket`, in
  `geom::bridge`, reusing `pocket_for_tool`'s preparation (smooth/simplify, clearance, depth
  override, profile axis turned by the rotation, finger holes shifted with the outline).
- The nest route keeps its greedy packer; the new route is the manual one. A caller that has
  no placements keeps using `/api/tools/{id}/bin` and `/api/bins/nest`.
- **The bin view is split**: the left pane is a 2D `<svg>` plane of the bin — the grid at its
  pitch, the wall inset boundary, every placed tool drawn as its own pocket outline with a drag
  handle and a quarter-turn rotate handle — and the right pane is the existing 3D viewer. A
  drag or a turn re-posts the layout and the 3D view follows. The first bin opens on the tool
  generated from the trace (placed, centred), which the backend answers itself.
- The UI shows the numbers the API sent (`x-sporvaerk-grid`, `-volume-mm3`, `-triangles`,
  `-watertight`); it computes no size, no inset and no grid.

## Out of scope

- A bin model beyond one tool placed at a time (multi-tool layout works on the API; the UI
  places the selected tool).
- Channels, labels, finger holes editing, partial bins (the legacy bin editor's extras).
- Snap-to-grid UI (the placed position is free; the backend owns the grid).
