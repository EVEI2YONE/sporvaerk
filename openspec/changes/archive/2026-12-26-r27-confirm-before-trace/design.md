# Design — r27-confirm-before-trace

## Decision: stop after the upload; the existing confirmation starts the trace

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | `onfile` uploads only and opens the Scale & trace step with the detected corners seeded; the existing `Apply paper scale` / `Apply caliper scale` click (which already posts the scale then traces) is the confirmation (taken) | — | dropping a photo makes exactly one request (`POST /api/traces`); no `/sheet` or `/trace` arrives until the button is clicked; clicking it then posts both and shows the result |
| 2 | Keep the auto-scale but add a "Confirm" checkbox before the trace | two confirmations for one action, and the scale is still applied before the user sees the corners | — |
| 3 | Add a confirmation dialog between the auto-scale and the trace | a modal on every photo; more surface for the same gate | — |
| 4 | Keep the stage strip and just skip the last two stages | the strip existed only to narrate the removed auto path — dead UI | no `stages` markup in `HomeStep.svelte`, no `Stage`/`STAGES`/`stageIndex`/`uploadPath` in `home.ts` |

## The flow of one drop (after)

1. `stage`-free `onfile`: `POST /api/traces` with the file bytes → `Uploaded { trace, paper, papers }`.
2. `uploaded = res`, `session = res.trace`; `step = 'trace'`.
3. TraceStep seeds the four corners from `trace.corners` (or an inset quad when none was
   detected) and shows the scale view. Nothing is scaled or traced yet.
4. The user drags the corners (or uses the caliper), then clicks Apply paper scale / Apply
   caliper scale → `onsheet` / `onreference` posts the scale and then `ontrace` runs the
   trace in the same click.
