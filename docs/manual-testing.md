# Manual testing — the tool → bin loop

How to run sporvaerk against a throwaway database and drive the whole chain: a stored tool
with a traced outline, the bin auto-sized around it, the STL downloaded and looked at in 3D.

Nothing here writes into the repo or your home directory: the database lives in a fresh
temporary directory, and the built UI is read out of the store.

## 1. Run it

Two processes in one terminal, or two terminals. The binary serves both the API and the UI.

```bash
# a throwaway database, a free port
db="$(mktemp -d)/sporvaerk.db"
nix run .#serve -- --port 8787 --db "$db"
# → sporvaerk: listening on 127.0.0.1:8787
#   sporvaerk: db /tmp/…/sporvaerk.db
#   sporvaerk: ui <store path>
```

`nix run .#serve` passes `--port`, `--db` and `--ui-dir` through: the last one points at the
built SPA. Open http://127.0.0.1:8787/ — the tool library and the bin panel are there.

For a develop loop the Vite preview proxies `/api` to 127.0.0.1:8787:

```bash
cd ui && pnpm dev        # http://127.0.0.1:5173, proxies /api and /health
```

## 2. Put real outlines in

Three traced outlines from the legacy install ship as fixtures. They are millimetres in the
tool's own frame (centred on the tool), with the legacy scale factor already applied:

| Fixture | Bounding box | Points |
| --- | --- | --- |
| `legacy-104x17` | 103.9 × 17.0 mm | 115 |
| `legacy-120x20` | 119.6 × 19.5 mm | 115 |
| `legacy-98x66` | 98.4 × 67.3 mm | 224 |

Seed a fresh database through the API (it is the same POST the UI's create form makes):

```bash
nix run .#demo-seed -- http://127.0.0.1:8787
# seeded legacy-104x17 → 3 tools
```

Or make a tool by hand in the UI: **Add a tool**, tick **use a sample outline**, pick one.
Then edit its outline in the **Outline** box (see §4 for the shape) and press **Save outline**.

## 3. Generate a bin

In the UI select the tool, then in the **Bin** panel:

- **Height units** (default 4 = 28 mm wall top)
- **Cutout depth (mm)** (default 20)
- **Top chamfer (mm)** (default 0 = no bevel; 0.5–2 mm is a real bevel)
- **stacking lip**, **magnets** checkboxes (both on by default)

**Generate bin** posts `POST /api/tools/{id}/bin` with those options, and the panel shows
what the solid is: volume, triangle count, the grid the auto-sizer chose, watertightness.
**Download STL** saves it; the 3D view below shows the same mesh (drag to orbit, wheel to zoom).

The same endpoint from the shell:

```bash
curl -sS -D - -o bin.stl -X POST \
  "http://127.0.0.1:8787/api/tools/1/bin?cutout_depth=20&cutout_chamfer=1&magnets=true&stacking_lip=true"
# x-sporvaerk-volume-mm3, -triangles, -watertight, -grid on the response
```

A bin is watertight when the header says `true`. A solid that is not watertight is a defect,
not a warning.

## 4. The JSON shapes

Everything is millimetres. Two frames, and this is the thing to keep straight:

- **The tool's frame** — the tool's own origin at its centre, y down on the page. Outlines
  and a tool's finger holes are in this frame.
- **The bin's layout frame** — from the bin's top-left corner, y down. Pockets, channels and
  the bin's options are in this frame.

`POST /api/tools` — create a tool (any field but `name` optional):

```json
{
  "name": "legacy-104x17",
  "thickness_mm": 20,
  "outline": [{"x": -52, "y": -8.5}, {"x": 52, "y": -8.5}, {"x": 52, "y": 8.5}, {"x": -52, "y": 8.5}],
  "smoothed": true,
  "smooth_level": 0.5,
  "finger_holes": []
}
```

`POST /api/tools/{id}/outline` — replace (or clear, with `[]`) a tool's outline. An outline
needs at least three points; one or two answers 409. This is what makes a bare tool bin-able.

`POST /api/tools/{id}/thickness-profile` — the stations along an axis, and the depth step:

```json
{ "stations": [{"u": 0, "thickness_mm": 33}, {"u": 50, "thickness_mm": 13}], "step_mm": 0.1, "axis_deg": 0 }
```

The response carries the `depths` the core rule derived — the UI shows those, it does not
recompute them.

A **finger hole** (or a bin-level **channel**, the same object: `sporvaerk_core::Cut`):

```json
{ "x": 0, "y": 30, "radius": 8, "shape": "circle", "rotation": 0, "depth_override": null }
```

`shape` is one of `circle` (ball dish), `cylinder` (drill), `square`, `rectangle`,
`filleted_rectangle`, `stadium`, `rounded_square`. `radius` is the radius (half the side for
squares); `width` and `height` apply to the rectangular family and default to `2 × radius`;
`corner_radius` is the rounded square's plan radius (default 20 % of the short side);
`depth_override` is the hole's own cut depth, else the placement's, else the bin's
`cutout_depth`.

`POST /api/bins/generate` — the raw geometry endpoint: a `BinSpec` plus `pockets`:

```json
{
  "grid_x": 2, "grid_y": 1, "height_units": 4,
  "magnets": false, "stacking_lip": false,
  "cutout_depth": 20, "cutout_chamfer": 0,
  "pockets": [{"points": [{"x": 21, "y": 10}, {"x": 63, "y": 10}, {"x": 63, "y": 32}, {"x": 21, "y": 32}]}],
  "channels": []
}
```

`POST /api/bins/nest` — several stored tools into one bin:

```json
{ "tool_ids": [1, 2, 3], "height_units": 4, "magnets": true, "stacking_lip": true, "padding": 0 }
```

The response headers carry the grid and each tool's quarter turn (`x-sporvaerk-rotations:
1:0,2:0,3:0`), and a channel in the body is clamped into the wall keep-out before the cut.

`GET /health` → `{"status":"ok","tools":3}`.

## 5. What to look at, and what a defect is

Bring a tool through the whole loop and judge the part, not the number:

1. **The outline is the tool.** Paste a rectangle 40 × 20 and a real traced outline; the
   panel's bounding box should match a caliper measurement within ~1 %.
2. **The bin is the auto-size.** A 40 × 20 pocket should auto-size to a 2×1 grid, a 104 mm
   long tool to 3×1, and the pocket must sit centred with ≥ 1 mm clearance per side.
3. **The solid is watertight.** `x-sporvaerk-watertight: true` on every generated bin. If a
   bin is not watertight, that is the defect.
4. **The lip and magnets** — with both on the wall rises by the lip profile (top at 32.4 mm
   for 4 height units) and every cell corner carries a magnet pocket.
5. **The bevel** — `cutout_chamfer` 1 mm should show a visible tapered top edge around the
   pocket, not a square shoulder.
6. **Finger holes and channels** — a `circle` is a ball dish (a scoop, not a drill); a
   `cylinder` is a drill; a channel cuts even when the bin holds no tools.
7. **The mesh in 3D** — no folds, no missing faces, no stray triangles; the STL downloads
   and opens in a slicer.

A defect is: a bin that is not watertight, a pocket off-centre by more than the clearance,
a volume that does not match a solid you can reason about, a UI field whose change does not
move the solid, or an error message that does not say which field was wrong.

## 6. What is not there yet

- **Photo → outline tracing.** There is no endpoint: outlines arrive as JSON, or from the
  three fixtures. Extracting an outline from a photo is its own milestone.
- **The 3D view is a viewer, not an editor** — orbit and zoom only.
- **Partial bins, inserts, text labels, half-grid bases** and the foam/tray outputs from the
  legacy pipeline are not ported.
- The UI exposes no finger-hole or channel editor yet: those are API-only for now.
