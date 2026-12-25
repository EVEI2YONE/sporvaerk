# Auto-trace on scale confirm, and the mask over the photo

## Why

The legacy flow traced the tool as soon as the scale was confirmed — one confirmation, then the
mask — and it laid the traced mask over the image the user was looking at. Ours asked for a
second click ("Trace the tool") and put the result in a separate panel, so a 28 s BiRefNet run
could finish with nothing visibly changed. The requested interaction is the tracefinity /
tooltrace.ai combination: **drag the corners (zoom/pan to be exact), confirm once, the tool is
traced and the mask is washed over the photo.**

## What Changes

- **One confirmation starts the trace.** Applying a paper scale or a caliper scale now posts
  the scale and then traces at once with the chosen model. The separate "Trace the tool" button
  becomes "Trace again" (for the other model or after adjusting the scale), and the buttons show
  "Scaling & tracing…" while both run.
- **The mask is served and laid over the photo.** `POST /api/traces/{id}/trace` answers a
  `mask_url`; `GET /api/traces/{id}/mask` returns the mask as an RGBA PNG the corrected photo's
  size, tinted `--accent` with the mask as alpha (stored on the trace row, migration 6). The
  result view lays it over the corrected photo at 55 % opacity under the outline rings, with a
  "show the mask overlay" toggle.
- **Both views zoom and pan.** The result view (corrected photo + mask) uses the same editor
  transform as the scale view, with its own zoom/pan state so switching tabs loses nothing.
  Zoom is the legacy editor's: 1.15 per wheel notch, range 50 %–2000 %, zooming out centres the
  photo in the frame.
- **The model select is shared state**: it seeds the auto-trace, and "Trace again" re-runs it.

## Out of scope

- A progress bar during the trace: the button text and the status line carry it.
- Editing the mask by brushing.
- Remembering the model across sessions.
