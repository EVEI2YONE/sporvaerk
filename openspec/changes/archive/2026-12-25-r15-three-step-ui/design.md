# Design - r15-three-step-ui

## Three steps, not four

The requested flow is three steps (Photo -> Trace -> Bin/3D) with the measurement inside the trace
step. So the step bar has exactly three chips; the Trace step contains the scale controls (paper
or caliper), the outline run and the candidate pick. The bar's hint line carries the "where am I /
what is next" information, in the spirit of Tooltrace's top bar without copying its wording.

## Why origin_mm and photo_mm are added to the trace response

An outline's points are relative to its own bounding-box centre (the tool frame). To draw that
outline over the corrected photo the UI needs where the centre sits: `origin_mm` (mm from the
sheet's top-left) and the photo's size in millimetres (`photo_mm`, the SVG viewBox). Neither is
derivable in the browser without re-running the contour trace, and computing either in the UI
would be a second implementation of a backend fact.

## Handles and coordinates

The uploaded photo is shown inside a wrapper whose width fills the pane and whose height follows
the image's own aspect; the SVG overlay uses `viewBox="0 0 width height"` and fills the wrapper,
so a pointer position maps to image pixels by one linear scale. Handles are clamped to the image;
the corners are sent TL, TR, BR, BL (the API re-orders defensively anyway). The caliper pair sends
the two points and the typed millimetre length; the mm/px the UI shows is the `mm_per_px` the API
returned, never a local division.

## The flow logic is a pure function

`stepStates` / `stepHint` / `nextStep` / `prevStep` / `canJump` in `lib/flow.ts` take
`{step, uploaded, scaled, traced, hasTool}` and return the chips with their state and
reachability. `App.svelte` renders that and nothing else decides where the user may go; vitest
settles the scenarios (fresh, after upload, after scale, after trace, after the tool).

## The 3D view

Legacy (`BinPreview3D.tsx`): STLLoader, geometry translated to centre X/Y and dropped to min z = 0,
group rotated -90 deg about X (z-up model in a y-up scene); a 30 deg EdgesGeometry overlay in dark
blue on the solid material; an "edges" mode with a translucent dark body and the accent-coloured
edges; Home/Top/Front/Right/Fit camera buttons; a 300 mm, 30-division grid floor in the XZ plane;
a viewport gizmo bottom-right; hemisphere light (#e8f8ff, #8899aa, 1.4) plus directional
(5, 10, 5, 0.7); orbit controls min 50 / max 500.

Ours keeps all of that and scales three numbers to the model instead of fixing them: the fit
distance is `radius * 1.15 / sin(fov/2)` (fov 50), the orbit limits become `0.4 * radius` and
`8 * radius`, and the grid grows to cover 4x the radius in 10 mm cells (minimum the legacy
300 mm). The camera math, the fit formula and the grid numbers are pure functions in
`lib/trace.ts` and unit-tested.

## Defaults

- Model: `birefnet-general-lite` with `isnet-general-use` as the fast option in the select.
- Paper: the detected suggestion when the upload found a sheet, else A4.
- Bin: the backend defaults (4 height units, depth 20, chamfer 0, lip + magnets on); the panel
  shows the numbers the API returned and lets the user change them.

## Rejected

- Keeping `BinPanel.svelte` beside the new step: two components rendering the same bin options is
  two implementations of one rule. `BinStep.svelte` replaces it, and the bin status line still
  ends with the `x-sporvaerk-*` headers the API sent.
- Copying the legacy `Bounds` auto-fit: it refits on every model change and fights the view
  buttons. The fit is computed once per solid from the bounding sphere and applied on mount.
