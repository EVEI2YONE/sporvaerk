# Design - r18-auto-trace-mask-overlay

## The mask as an RGBA PNG, not a blend mode

The overlay must read as an accent-coloured wash the photo shows through. Two ways: a grayscale
mask with CSS `mix-blend-mode`/`mask-image`, or an RGBA PNG whose alpha is the mask. The RGBA
route is chosen because it needs no blend-mode support and no per-browser prefix, and the
browser compositor draws it as one ordinary image. `sporvaerk_trace::mask_png` writes the
accent `#7ab8ff` (the same `--accent` the UI's stylesheet uses) with the mask byte as alpha, so
the colour lives in one place in the backend and the UI's `opacity: 0.55` scales it.

The mask buffer is stored on the trace row rather than recomputed: the trace handler already
holds the `GrayImage` in memory, the PNG is 169 kB for a 2100 × 2970 mask, and a refresh of the
page must not re-run the model. Migration 6 adds `mask BLOB` to `traces`; `Trace.mask_png` is
`#[serde(skip)]` like `photo`.

## Why the trace survives a re-render but not a new scale

A new scale (`/sheet`, `/reference`) is a new geometry, so the old outlines and mask no longer
apply: the handlers clear `traced`, `picked`, `traceMs`, and bump the corrected-photo rev. A
new trace bumps the mask rev so the overlay image re-fetches, and resets the result zoom
because the mask is a new image at the same size.

## Auto-trace in `App.svelte`, not inside the API

`POST /api/traces/{id}/sheet` still only records the scale and answers the session — the API
contract is unchanged, and a client that wants scale-without-trace (a future batch flow) keeps
it. The auto-trace is `onsheet`/`onreference` awaiting `ontrace(model)` right after the scale
post succeeds. A scale failure returns before the trace, so a bad quad never starts a 28 s run.
The model is UI state seeded to `birefnet-general-lite`, the strongest model.

## One editor transform, two views

The scale view and the result view are the same `.wrap → .stage(img, svg)` structure with the
same `stageTransform(zoom)`. The zoom is `ZoomState {scale, tx, ty}`; the views keep separate
states (`zoomPhoto`, `zoomResult`) so switching tabs is lossless. The result view's `wrap` has
the corrected photo's aspect ratio (`photo_mm`) and its SVG viewBox is `photo_mm`; the mask
image is laid over the corrected `<img>` at `inset: 0`, `opacity: 0.55`, under the ring paths.

## Legacy zoom numbers

`ZOOM_FACTOR = 1.15`, `MIN_ZOOM = 0.5`, `MAX_ZOOM = 20` from `/tmp/tf-work/frontend/src/lib`.
Below 100 % the photo is centred in the frame (`clampPan`), so zooming out shows a smaller
image on a dark field rather than a pinned corner.

## Rejected

- Drawing the mask over the *original* photo: the mask is the corrected photo's size and frame;
  the corrected photo is what the mask belongs to (the r17 finding).
- Hiding the mask behind a separate tab: the requested overlay is the point; a checkbox keeps it
  switchable for reading the outline alone.
- A second "Trace" button kept as the primary: the request is one confirmation, so the primary
  action is "Apply … scale" and the trace follows.
