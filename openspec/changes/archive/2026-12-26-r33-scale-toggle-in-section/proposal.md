# r33 — the view control lives in the Scale section

## Why

r32 left "Adjust the scale" as the only control in the canvas toolbar after a trace — a lone
button above the photo whose only job is to reach the Scale section in the inspector. The owner
asked for it to move into the Scale section so the toolbar is pure viewport chrome.

## What Changes

- `TraceStep.svelte`: the view control moves out of the canvas toolbar into the Scale section's
  summary row (`details.sec > summary`), so it is visible whether the section is open or not.
  Its click is guarded (`preventDefault` + `stopPropagation`) so pressing it never also toggles
  the `<details>`. The toolbar drops its post-trace `.modes` wrapper entirely and keeps only
  the zoom cluster, still right-aligned (`margin-left: auto` on `.zoom`).
- Label behaviour and `scaleViewLabel` are unchanged: "Adjust the scale" ↔ "← Back to the
  traced result"; the pre-scale Paper corners / Caliper measure pair stays in the toolbar.
- Spec delta: one `ui` requirement modified (the view control's home; a scenario for the
  zoom-only toolbar). `docs/manual-testing.md` §2.3 follows.

## Capabilities

- **Modified Capabilities**: `ui` — "A trace's result is shown in the editor pane".

## Out of scope

- Moving the pre-scale Paper corners / Caliper measure pair out of the toolbar (it is a genuine
  mode choice; only the post-trace lone button was the complaint).
- Any change to the toggle's logic (`toggleView`), labels, or helper tests.
