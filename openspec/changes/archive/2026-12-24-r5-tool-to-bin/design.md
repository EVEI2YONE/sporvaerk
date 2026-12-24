# Design — r5-tool-to-bin

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Placement rules are **pure core functions** (auto-size, grid fit, centring, profile fractions, effective depth), the geometry application in `geom::bridge` | re-implementing them in the API handler (two copies of one rule) | every rule has a core test; the API test asserts the grid the core rule implies |
| 2 | Clearance is applied by the **kernel's offset**, miter join (`offset_with_params(c, 2, 2.0, 0)`, largest component) — the legacy `buffer(c, join_style=2)` | growing the bounding box (wrong for a non-rectangular outline); `polygon` inflate (a second geometry dependency) | the 40×20 outline with 1 mm clearance in a 2×1×4 bin: pocket 42×22, bin volume **75346.2506** = 93826.2506 − 18480 exactly |
| 2b | **The legacy volume is not the oracle for pocket cuts; the ideal prism is.** The legacy `CrossSection.area()` reports 923.99784 for an exact 42×22 rectangle (float32), so it cuts 0.0432 mm³ short at 20 mm — the same at any footprint, proportional to depth | keeping "match the legacy number" as the pocket oracle (it silently accepts a 0.04 mm³ error, and hides whether the difference is ours) | `a_rectangular_pocket_removes_exactly_its_prism`: cuts are 18480.000000 / 9240.000000 / 4620.000000 / 4000.000000 with tolerance 1e-6; the legacy generator on the same specs gives 18479.95683 / 9239.97841 / 4619.98921 / 3999.95683 |
| 3 | Auto-size uses the **outline's bounding box** plus the interior inset and a 0.5 mm margin: `need = span + 2·inset + 2·pre + 0.5`, `cells = max(1, ceil(need / (42·snap)))` | fitting the outline's area or its rotated bounds | `auto_size(42, 22, 1.6, 0, false) == (2, 1)`, `auto_size(35, 20, 1.6, 0, false) == (1, 1)` |
| 4 | The profile is stored as **fractions of the outline's own extent** (`fraction_stations`), the axis turned by the placement rotation (`placed_axis`) | storing absolute `u` along the outline (breaks as soon as the outline is smoothed, cleared or moved) | `a_profile_becomes_fractions_of_the_outline_extent` (out-of-range clamps, rotation turns the axis only); the profiled bin volume 80226.2873 still matches through the bridge |
| 5 | The outline lives in the store as **JSON on the tool row** (migration 2), not its own table | a `tool_outlines` table (a 1:1 child row for a blob) | `an_older_store_migrates_to_the_outline_schema` reads a version-1 database and lists the tools |
| 6 | `POST /api/tools/{id}/bin` returns the STL with `x-sporvaerk-grid`; any omitted query field is auto-sized | a JSON response describing the bin (the STL is the artifact) | the api test reads the grid header and the STL bytes |
| 7 | Smoothing is **not** added this change; `offset_rings` is the only outline transform | porting Chaikin now (no tool can yet carry a raw traced outline marker for it) | see Out of scope |

## Out of scope this change

Chaikin smoothing (the legacy `prepare_for_generation(smoothed=True)` path) is not ported:
nothing stores whether an outline was already smoothed. Multi-tool placement (nesting more
than one tool in one bin) is still the deferred drawer-layout/nesting work; this change places
one tool centred.
