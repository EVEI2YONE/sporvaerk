# r73-drawer-parametric-controls: the drawer's parameters become sliders and switches that fill it

## Why

The Bin settings drawer shows every bin parameter as a plain text field, one per line, in a
fixed 300 px column, and the base booleans as bare checkboxes. The owner asked for the
parametric options to take the drawer's full width before stacking, for consistent modern
padding and clearance, and for each option to use the selector its value calls for.

## What Changes

- `ui/src/lib/drawer.ts`: slider spans for height units (1..20, step 1), clearance (0..5 mm,
  step 0.05) and top chamfer (0..5 mm, step 0.25); `depthSlider(ceiling)` spans the cutout
  depth from the API's 5 mm floor to the ceiling the API reports; `parseMaxDepth` reads that
  ceiling from `x-sporvaerk-max-depth-mm`; `sliderValue` clamps a typed value for the thumb.
- `ui/src/components/SliderField.svelte` (new): one parameter as a labelled range slider
  beside its typed field and unit.
- `ui/src/components/BinStep.svelte`: Dimensions, Cutout and Base use SliderField and
  `role="switch"` switches; each group's body is a wrapping field row that fills the drawer;
  the drawer column is fluid (`clamp(260px, 24vw, 380px)`); hole and channel rows are compact
  wrapping field cards.
- `ui/src/app.css`: the spacing scale (`--space-1..5`, `--control-h`).
- `sporvaerk-geom`: `max_pocket_depth(height_units)` is the one pocket depth ceiling;
  `build_bin` clamps to it.
- `sporvaerk-api`: every bin answer carries `x-sporvaerk-max-depth-mm` so the depth slider's
  ceiling is the generator's own number, not a rule in TypeScript.
- Specs: ADDED `ui` requirement "The drawer's parameters are sliders and switches that fill
  its width"; ADDED `geometry` requirement "A bin answer reports the pocket depth ceiling".
- Docs: `docs/manual-testing.md` §4, `ui/docs/design.md`, `nix/ui.nix` bundle check.

## Out of scope

- The legacy Nest tools button, Optimise orientation group and Padding slider: the layout
  route has no padding field and no nest action is wired in the bin view.
- Per-hole and per-channel numeric fields keep typed inputs; only their rows get the shared
  field layout.
