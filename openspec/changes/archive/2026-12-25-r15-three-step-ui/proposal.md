# The three-step page: photo, scale, outline, bin and 3D

## Why

R13 built the tracing chain and R14 put it on HTTP, but nothing in the browser can reach any of
it: the UI is still a tool registry with a JSON textarea for outlines. The MVP is the workflow the
legacy app had and Tooltrace makes feel natural: drop a photo, pin the scale, trace the tool,
build the bin and look at it. One page, three always-visible steps, a top bar that says where you
are and what is next.

The legacy 3D preview (`BinPreview3D.tsx`) is the reference for the viewer: the mesh resting on a
grid floor, a 30-degree edge overlay, solid/edges, Home/Top/Front/Right/Fit, an axis gizmo. The
previous viewer was a bare orbit canvas; this change brings it to parity and scales the orbit
limits to the model instead of fixing them at 50..500.

## What Changes

- **Backend (small):** `POST /api/traces/{id}/trace` additionally answers `photo_mm` (the corrected
  photo's size in millimetres) and `origin_mm` per outline (its bounding-box centre in
  corrected-photo millimetres from the sheet's top-left), so the UI can place an outline over the
  corrected photo. `sporvaerk-trace`'s `Outline` carries `origin_mm`.
- **UI flow:** one page with a step bar (Photo -> Scale & trace -> Bin & 3D), a Photo drop zone,
  a Trace step with two scale paths (four draggable paper corners + paper select, or two draggable
  caliper handles + millimetre field) and the outline candidates overlaid on the corrected photo,
  and a Bin step that creates the tool from the chosen outline and auto-builds the bin. The pure
  flow logic and geometry (step states, hints, next; corner order, clamping, camera math, SVG ring
  paths) live in `ui/src/lib/{flow,trace}.ts` and are unit-tested.
- **3D view:** `BinViewer` rewritten to the legacy's conventions (centred mesh, dropped onto z = 0,
  rotated -90 deg about X, 30 deg `EdgesGeometry` overlay, solid/edges toggle, five view buttons,
  grid floor, axis gizmo, hemisphere + directional light, orbit limits scaled to the radius).
- **Gate:** `ui-tests` runs the new pure tests and `svelte-check`; `ui-build` asserts the bundle
  carries `/api/traces`, the step labels and both scale paths.

## Out of scope

- Finger-hole and channel editing from the traced outline.
- Perspective correction of the caliper scale: the reference path scales the photo as-is, as
  R13/R14 shipped.
- Serving the raw uploaded photo back to the browser: the Trace step shows the local file the
  user just uploaded, and the corrected photo comes from the API.
