# r32 — the workbench's two outline actions

## Why

The owner, looking at the traced result on the workbench, named three things wrong with its
action hierarchy:

- "Edit outline points" — one of the two post-trace primary actions — sat in the canvas
  toolbar, rendered as a neutral peer of the zoom buttons and of "Adjust the scale".
- "Adjust the scale" shared a tab pair with "Traced result", so the page carried a button
  whose only meaning was "you are here", and the rare control that changes the scale was
  given equal billing.
- "Pick the tool outline" was a blue-accent row with a single candidate, i.e. a control that
  cannot be edited, wearing the colour reserved for actions.

## What Changes

- The canvas toolbar loses the "Traced result / Adjust the scale" tab pair; a single quiet
  control flips between the traced result and the scale view (label "Adjust the scale" ↔
  "← Back to the traced result"). No button labelled "Traced result" remains.
- The inspector ends with one action row when an outline is picked: **Edit outline points**
  (tonal accent) and **Continue to bin →** (filled accent). While the point editor is on the
  row is **Done** + **Save outline**; "Continue to bin" is not offered while edits are
  unsaved. The edit toggle leaves the canvas toolbar.
- The candidate picker is rendered only when the trace answered more than one candidate,
  and its selection is neutral (raised row + ✓), never the accent border.
- The Scale inspector section opens when the scale view is shown, so "Adjust the scale"
  lands with the controls it needs.

## Capabilities

- **Modified Capabilities**: `ui` — the trace result requirement, the candidate overlay
  requirement, the zoom requirement, the point editor requirement (placement).
- **Added Capabilities**: none (the behaviors live in `ui`).

## Out of scope

- Redesigning the bin page or home library.
- Moving the bin-page primary buttons to the same filled treatment (they keep their current
  accent-outline style; a follow-up can adopt the `cta-*` classes).
- Any backend change.
