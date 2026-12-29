# r71-tray-generators: the Gridfinity tray and its foam sheet come to the Rust stack

## Why

The legacy `outline2tray` and `tray2foam` (D34: "the legacy `outline2foam`/`outline2tray`/
`tray2foam` outputs") are the last Python generators left. `outline2tray` shelled out to
SolidCraft and its pinned Gridfinity plugin to build a bin; this tree already builds
Gridfinity bins itself (`geom::build_bin`, `bin_interior_inset`, the shelf packer in `foam`),
so both generators port natively and the Python/CAD dependency drops out. `tray2foam` is a
thin re-read of the tray manifest into the `foam` sheet format.

## What Changes

- `backend/crates/api/src/tray.rs`: the tray model — `Fit`, `choose_bin` (smallest bin by
  area whose interior holds every buffered outline; `height_units = max(2, ceil((depth +
  floor) / 7))`, ≤ 20; forces a size via `cells`; refuses a bin that cannot hold the
  outlines), `pocket_svg` (mm, y negated, 1 mm viewBox pad, holes as white polygons),
  `pocket_centre`, `tray_spec` (BinSpec: solved grid/units, solid interior, stacking lip on,
  no magnets), `tray_pockets`, `manifest`.
- `backend/crates/api/src/tray2foam.rs`: the tray→foam port — `read_tray_manifest`,
  `read_pocket_svg` (the pocket SVGs, DTD/ENTITY refused), `sheet_from_tray` (panel = the
  bin's outer footprint, pockets at the tray's positions shifted by the lip margin, bbox
  agreement within 0.05 mm, `--foam` must exceed the tool depth, `cut.base_mm` recorded),
  `tray_foam_manifest`/`tray_foam_dxf`/`tray_foam_svg`.
- Routes: `POST /api/tray/manifest`, `/api/tray/stl` (STL with `x-sporvaerk-*` headers for
  cells, units, outer size, pockets), `POST /api/tray/pocket/{i}`; and
  `POST /api/tray2foam/sheet`, `/sheet.dxf`, `/sheet.svg`.
- `ui/src/lib/api.ts`: `trayBin`, `trayStlFile`, `trayPocketFile`, `trayPocketTexts`,
  `tray2foamSheet`, `tray2foamFile` and their types.
- `ui/src/components/TrayStep.svelte` + a `tray` view: tool depth, min floor, clearance, web,
  margin, a tool pick, Plan tray → summary + STL and per-pocket SVG downloads, then a foam
  thickness and Build foam sheet → DXF/SVG downloads with the base note. `nav.ts`, `App.svelte`
  and `HomeStep.svelte` gain the view and the home-bar button.
- Tests: 9 tray + 10 tray2foam parity tests in `tray_tests.rs` / `tray2foam_tests.rs`
  (smallest bin 2×3 with the 90° turn for a 100×40 outline, height units, forced-bin refusal,
  watertight STL at the outer size, pocket SVG viewBox padding, interior ring as a white
  polygon, manifest fields; tray2foam: panel = outer footprint, pocket bbox = tray bbox +
  margin, thin-foam refusal, thin-base note, bbox disagreement refusal, DXF/SVG shape,
  identical repeat runs).
- Spec delta: new capability `tray` (and spec deltas for `outline2tray`/`tray2foam` updated
  to the Rust surface). `docs/manual-testing.md` §7: the Tray view.

## Out of scope

- The SolidCraft plugin path: this tree builds its own bin, so a tray has `bin.stl` +
  `pocket-<i>.svg` + `manifest.json` and no `bin.step` / `bin.sc` / `script.json` (no STEP
  writer, no SolidCraft design format).
- Text labels, inserts, partial bins, half-grid bases, the M2 router bevel.
