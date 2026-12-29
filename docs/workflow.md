# Workflow: from a tool in the hand to a pocket in a drawer

The procedure the pipeline is built around. Every measurement has a second, independent check,
because a traced outline is only as good as its scale and a cut foam panel is irreversible.

## 1. Capture (phone on a fixed mount)

- Rig: phone clamped above the bench at a fixed height, fixed lens, fixed white balance and
  light; a sheet of A4, Letter, A3 or Tabloid paper as the calibration plane. Tools may
  overhang the paper; the tracer handles it.
- One station for every photo: same distance, same lighting, same paper corner marks visible in
  frame. A photo station saved in Tracefinity records the setup.
- Complex or tall objects (drill bodies, power tools, anything with an undercut) would be a
  photo set for photogrammetry; RealityScan is out of scope for these releases (D32) and the
  pipeline traces from a single top-down frame.

## 2. Measure (digital caliper) and calibrate

- The caliper is the ground truth. For each tool record two overall dimensions (length,
  width) and, where the pocket needs it, the height. These go in the tool's notes and are used
  to check the traced polygon's bounding box.
- Scale comes from the paper corners (or a scale bar in a photogrammetry scene). After tracing,
  compare the polygon's bounding box against the caliper numbers; a mismatch above ~1 % means
  the calibration or the photo orientation is wrong — redo, do not scale by eye.
- Shadowfoam needs the tool's depth as well as its outline: measure thickness of the tool where
  it sits in the foam, plus the foam sheet thickness. Leave ~10 mm of foam as the base.

## 3. Trace (Tracefinity, local models)

- Upload the photo, adjust the paper corners, then trace. Two BiRefNet V2 weights ship:
  `birefnet-v2-lite` (fast, ~3 s) and `birefnet-v2` (the default, ~9 s, the strongest local
  mask). Switch models and trace again where the first mask is ragged or picks up shadow.
- Save only outlines that pass the caliper check. The tool library is the asset: a tool saved
  once is reused in every drawer.
- Group tools into a project per drawer or per category.

## 4. Produce

| Target | Producer | Output | Notes |
| --- | --- | --- | --- |
| Gridfinity bin | the Bin step (backend) | STL | 42 mm grid, magnet holes, stacking lip; cutout clearance and chamfer are bin settings; `POST /api/bins/*` |
| Foam cut sheet | the Foam view (`api::foam`) | 1:1 DXF + SVG + manifest | `panel` layer = drawer inside size; `pocket` layer = one closed contour per tool with fit clearance (start 0.4 mm); ≥ 5 mm web between pockets; printable SVG with the 22 mm check strip |
| Gridfinity tray with pockets | the Tray view (`api::tray`) | STL + pocket SVGs + manifest | smallest bin holding the buffered outlines, solid interior with stacking lip, each pocket cut to the tool depth; no STEP or `.sc` here |
| Shadow foam from a tray | the Tray view (`api::tray2foam`) | 1:1 DXF + SVG + manifest | the same tray as a foam block: panel = bin outer footprint, pockets at the tray positions; foam > pocket depth, base < 10 mm noted |
| Shadowbox / enclosure | (not a built output) | — | the tray generator covers the bin + pockets case; a boxed enclosure would be its own change |

## 5. Cut and print

- **Shadowfoam (official method):** print the 1:1 sheet, place it on the foam, hold a scalpel
  like a pencil at 90° to the foam and trace the contour; remove the tool, re-cut to depth
  following the same line, keep the base, then peel the laminate layers of each pocket from a
  point. The 45° bevel is a router cut (Kaizen style), not the hand method — use the optional
  inset contour only for a router.
- **Gridfinity:** slice the bin STL/3MF in the installed slicer; print baseplates for the
  drawer, fill cells with bins.
- **Verification after cutting:** try the tool in the pocket before peeling the last layer; a
  tight pocket is fixed by peeling one more layer, a loose one is not fixable — that is why
  clearance starts small and the calibration is checked first.

## 6. Complex objects

Photogrammetry from a scan (RealityScan on Windows) is out of scope for these releases
(D32). The tools the pipeline covers are traced from a single top-down photo; a complex
object's outline is drawn in the Trace step and calibrated against the caliper.

## Data locations

| What | Where |
| --- | --- |
| Tracefinity state (tool library, photos, exports) | `--data-dir` (default `${XDG_DATA_HOME:-~/.local/share}/sporvaerk`) |
| Shared folder between Windows and the guest | `~/tools-data` (WSL) = `\\wsl.localhost\NixOS\home\nixolotl\tools-data` (Windows) |
| Drawer layouts and cut sheets | `$DATA/drawers/<drawer-name>/` |
| Scan photo sets and meshes | `$DATA/scans/<name>/photos`, `$DATA/scans/<name>/mesh` |
