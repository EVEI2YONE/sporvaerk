# Design — r70-foam-sheet

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Port the legacy `outline2foam` **algebra into Rust on the existing kernel** (`bridge::offset_rings` for the clearance, `smooth::prepare_outline` for the smoothing) instead of shelling out to the Python CLI | a Nix package calling the Python generator (a second runtime, a second dependency set, two projects to keep in step); rewriting the shelf packer differently (parity is the point) | `clearance_expands_the_pocket`: 100×40 at 0.4 → 100.8×40.8 within 0.01, the legacy test's number |
| 2 | The sheet is planned in the **API from stored tools** (`/api/foam/sheet*` takes the drawer, clearance, web and an optional tool id list; empty = every traced tool) | a CLI binary with SVG inputs (the app no longer stores SVG outlines; the library's `Vec<Point>` is the source) | route test `a_foam_sheet_manifest_has_three_pockets` over a store with three 1:1 legacy fixture tools |
| 3 | A pocket is the smoothed outline grown by the clearance, **largest piece wins** (the legacy `_pocket_polygon` rule) | keeping every piece (a split outline would emit a pocket per fragment) | `plan` on the legacy fixtures: three pockets, every pocket inside the web margin |
| 4 | The **same DXF shape** the legacy wrote: R2010 header, `$INSUNITS 4`, layers `panel`/`pocket`/`label` (7/1/3), one closed panel LWPOLYLINE, one per pocket (+ holes), one TEXT label per pocket, no LINE (no ruler a cutter would follow) | an ezdxf port (a dependency) or an SVG-only output (harder to cut) | `the_dxf_panel_is_the_drawer_size`: exactly 1 panel, 3 pockets, 3 labels, no ruler id |
| 5 | The **SVG page is 22 mm taller than the drawer** with the panel at the top and the check strip (instruction + 100 mm and 3 in rulers + ticks) below; the DXF never carries the rulers | a separate "print" page with the panel centred (the legacy page is what the spec pins: 500×400 drawer → 500×422 page, panel_y 22) | `the_svg_page_has_the_check_strip` + `manifest_reports_page_and_rulers` |
| 6 | A refusal is a **409 naming the tool and both sizes**; a sheet with no tools is a 409 saying so | a 200 with an empty sheet (an empty page is not a plan) | `an_oversized_tool_is_refused_by_name` (hammer, 600, 500), `a_foam_sheet_with_no_tools_is_a_409` |
| 7 | The UI is a **`foam` view** reached from the home bar and the header stops once a tool exists, with the fields, a tool pick, Generate and the two download links | a modal in BinStep (the sheet is not the bin's output) | `nav.test`: `viewStops('foam', …)`, `stopLabel('foam')`; browser proof: home button → foam view → Generate → summary + two links |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Parity tests | `cargo test -p sporvaerk-api --lib foam` | 9 passed |
| Route tests | `cargo test -p sporvaerk-api --lib` | 72 passed, 0 failed |
| UI | `pnpm test`, `pnpm check` | 20 files / 259 passed; 0 errors 0 warnings |
