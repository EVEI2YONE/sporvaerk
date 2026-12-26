# r27 — confirm the scale before the trace

## Why

Dropping a photo on Home ran the whole start of the flow by itself: it applied the detected
sheet corners to `/sheet` and immediately posted `/trace`, with the user never seeing or
confirming the paper edges the scale is computed from (`App.onfile` → `setTraceSheet` →
`runTrace`). A wrong corner detection therefore produced a trace at the wrong scale before
anyone could correct it. The owner asked for the trace to start only after the scale is
confirmed, and for the simplest change that holds.

## What Changes

- `ui/src/App.svelte` `onfile`: uploads the photo and opens the Scale & trace step with the
  detected corners seeded. No `/sheet` and no `/trace` until the user confirms the scale.
  The existing confirmation path is unchanged: `Apply paper scale` / `Apply caliper scale`
  posts the scale and then traces (`App.onsheet` / `App.onreference` → `ontrace`).
- `ui/src/components/HomeStep.svelte`: the uploader copy no longer promises automatic
  scale + trace; the stage strip is gone (it narrated the removed auto path).
- `ui/src/lib/home.ts`: `Stage`, `STAGES`, `stageIndex` and `uploadPath` removed with the
  auto path; `home.test.ts` drops their tests.
- `openspec/specs/ui/spec.md`: the auto-trace requirement is replaced by "The home page
  only uploads the photo"; the stage-strip requirement is removed.

## Out of scope

- The `Apply paper scale` / `Apply caliper scale` buttons still start the trace in the same
  click once the user confirms — that is the confirmation point and stays as it is.
- No change to the backend, the trace API, or the smoothing/symmetry flow.
