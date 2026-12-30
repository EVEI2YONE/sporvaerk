# Design — r73-drawer-parametric-controls

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Every numeric bin parameter is a slider beside its typed field; the slider and the field write one value | slider alone (loses exact entry); field alone (the ask) | `sliderValue('30', 1..20)` clamps the thumb to 20 while the field keeps 30; browser: slider to 6 reads 6 in the field |
| 2 | The cutout depth slider's ceiling is the API's `x-sporvaerk-max-depth-mm` (`height_units × 7 − 4.75 − 2`), never a formula in TypeScript | computing `h*7 − 6.75` in the UI (a rule in the UI); a fixed 0..40 span (offers depths the generator clamps) | red: `POST /api/bins/layout` at height 4 answers `21.2500`; `depthSlider(21.25)` → max 21.25 |
| 3 | Slider spans are UI affordances: height 1..20 u step 1, clearance 0..5 mm step 0.05, chamfer 0..5 mm step 0.25, depth 5..ceiling step 0.25 | unconstrained number fields (no drag); a slider for clearance only (r52 D5) | `sliderValue` tests; the typed field still takes any value |
| 4 | The base booleans become `role="switch"` switches on the same `data-testid`s (`stacking-lip`, `magnets`) | bare checkboxes (the selector the ask names as one of several) | browser: `[data-testid=magnets]` is `role=switch`, click → unchecked, summary `stacking lip · no magnets` |
| 5 | The drawer column is fluid `clamp(260px, 24vw, 380px)`; each group body is a wrapping `.fields` row (fields `flex: 1 1 9.5rem`) so fields share a line before stacking | fixed 300 px column (wastes width); fixed two-column grid (breaks at 260 px) | screenshot at 1280 and 900 px: two fields per row in Cutout at 380 px, one per row at 260 px |
| 6 | Spacing reads tokens in app.css (`--space-1..5`, `--control-h`) used by the drawer's padding and gaps | literal rem per rule (drift) | `grep -c "var(--space-" BinStep.svelte` > 0; no raw padding left in the drawer's rules |
| 7 | Hole and channel rows become `.hole-row` field cards (label above control, wrapping, `flex: 1 1 4.5rem`) | leaving the unlabelled inline row (labels and inputs float without a row) | svelte-check clean; the row wraps inside 260 px without overflow |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (ui) | `pnpm test -- drawer` | see tasks.md |
| Red first (api) | `cargo test -p sporvaerk-api max_depth` | see tasks.md |
