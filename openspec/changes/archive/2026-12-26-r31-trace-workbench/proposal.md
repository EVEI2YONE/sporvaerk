# r31 — one trace workbench page

## Why

The owner rejected the three-step wizard: the step bar, the "Step 2 of 3 — …" hint and the
"Step 2 · Scale & trace" heading repeat the same fact three times, and the instruction wraps
inside the bar at 1440 px. The trace page should be one workbench: canvas in the centre, an
inspector on the right whose sections collapse to the value they resolved.

## What Changes

- Remove `StepBar.svelte`, the step chips/Back/Next and the per-step hint from the app; the
  flow state stays internal to `App.svelte` (`home | trace | bin`) and `lib/flow.ts` plus its
  test are deleted.
- `TraceStep.svelte`: no "Step 2 · Scale & trace" heading; the right column becomes an
  inspector of collapsible sections (`Scale`, `Trace`, `Outline`) whose summaries carry the
  resolved value (sheet + mm/px, model + candidates, point count + size in mm).
- Navigation without the bar: the header brand returns to the home library; the bin page
  offers a return to the trace workbench when a photo is in play.
- `nix/ui.nix`: drop the two bundle greps for the deleted step labels; docs updated.

## Out of scope

- Extracting `CanvasStage`/`PointEditor` components out of `TraceStep.svelte` — a pure
  refactor with no observable change; the pure modules (`zoom.ts`, `edit.ts`, `history.ts`,
  `shortcuts.ts`) already exist and are unchanged.
- A bin page redesign (it keeps its layout; only a back control is added).
- A drawn/typed outline source (deferred by the owner).
- A landing page.
