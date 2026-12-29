# r70-foam-sheet: the drawer foam cut sheet comes to the Rust stack

## Why

The legacy Python `outline2foam` (D34: "the legacy `outline2foam`/`outline2tray`/`tray2foam`
outputs") is the one legacy generator whose inputs the Rust app already holds: tool outlines
in mm with interior rings, a clearance, a drawer size and a foam thickness. The legacy CLI
took SVG files on disk and wrote `sheet.dxf`, `sheet.svg` and `manifest.json`; nothing in
the Rust tree writes a 1:1 foam sheet. Porting it onto the existing outline and offset code
(`bridge::offset_rings`, manifold) drops the Python dependency and gives the app a drawer
foam output. `outline2tray` and `tray2foam` need a tray compartment model the app does not
have yet and stay out of this change.

## What Changes

- `backend/crates/api/src/foam.rs`: the sheet model — `SheetTool`, `SheetPocket`, `Sheet`,
  `Ruler`, `RULERS`, `CHECK_STRIP_MM = 22`, `RULER_X0 = 5`, `CHECK_INSTRUCTION`; `plan`
  (deterministic shelf packing, input order, quarter turns 0 then 90, web between pockets and
  to the edge, legacy refusals naming the tool and both sizes), `check_separation`,
  `manifest`, `write_dxf` (R2010, mm, layers `panel`/`pocket`/`label`), `write_svg` (page
  22 mm taller than the drawer, panel at the top, the two rulers and the print instruction in
  the strip, no rulers in the DXF).
- `backend/crates/geom/src/bridge.rs`: `offset_points_outline` — the `Point`-facing way into
  `offset_rings` (clippy clean, no duplicate winding rule).
- `backend/crates/api/src/foam_api.rs` + routes: `POST /api/foam/sheet` (manifest JSON),
  `POST /api/foam/sheet.dxf`, `POST /api/foam/sheet.svg`; a refusal is a 409 naming the tool.
  `POST /api/foam/sheet` with no tools in the library is a 409.
- `ui/src/lib/api.ts`: `FoamBody`, `FoamManifest`, `foamSheet`, `foamFile`.
- `ui/src/components/FoamStep.svelte`: drawer width/height, foam thickness, clearance, web, a
  tool pick (all / chosen), Generate → manifest summary + Download DXF / Download SVG.
- `ui/src/lib/nav.ts` + `App.svelte` + `HomeStep.svelte`: a `foam` view, reachable from the
  home bar's "Foam cut sheet" button and from the header stops once a tool exists.
- Tests: 9 parity tests in `foam_tests.rs` (legacy fixtures: 500×400 drawer, 0.4 mm clearance,
  100×40 outline → 100.8×40.8 pocket, web respected, oversized refusal names the tool, panel
  500×400 in the DXF, byte-identical repeat runs, 422 mm SVG page with both rulers, 100 mm
  ruler ticks, manifest fields) and 5 route tests in `lib.rs`.
- Spec delta: new capability `foam`. `docs/manual-testing.md` §7: the Foam step.

## Out of scope

- `outline2tray`, `tray2foam`, text labels, inserts, partial bins, half-grid bases, the M2
  router bevel.
- A UI for editing the manifest (the sheet is a download, not an editable model).
