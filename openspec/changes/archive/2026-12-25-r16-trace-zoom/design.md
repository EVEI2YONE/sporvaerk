# Design - r16-trace-zoom

## The transform, and why the maths is a pure module

The photo and its SVG overlay sit inside one `.wrap`, whose box has the photo's own aspect ratio
(so the two never drift apart), and inside that a single `.stage` carries
`translate(tx, ty) scale(s)` with `transform-origin: 0 0`. Pointer positions in CSS pixels are
mapped to image pixels by inverting exactly that transform, so a handle dropped anywhere in the
zoomed view lands on the pixel under the cursor.

All of it is pure arithmetic in `lib/zoom.ts`: `clampZoom`, `clampPan`, `zoomAbout`, `zoomTo`,
`panBy`, `toImagePoint`, `stageTransform`, `imageLength`, `handleRadius`, `nudgeDelta`. Nothing
in it reads the DOM, and vitest settles every rule — that zooming about a point keeps the image
point under it stationary, that panning stops at the content edge, and that the on-screen handle
size is constant under both zoom and resolution.

## Why the pan handler checks the event target

Svelte 5 delegates `pointerdown` on a component to the root, so a handle's `stopPropagation()`
runs after the wrap's own listener has already fired — the first version panned the photo while
dragging a corner. The wrap's listener now skips a press whose target is inside a `.handle`, which
does not depend on delegation order. (Found in the browser, not by the type check.)

## Handle sizing: a CSS pixel, converted

A handle is drawn inside the scaled stage, so a size in SVG units shrinks by the zoom — and a
size in image pixels additionally shrinks on a high-resolution photo (22 px of 2800 is a dot).
The size is therefore specified in CSS pixels and converted with `imageLength`:
`screenPx * imgW / (wrapCssWidth * zoom)`. `ResizeObserver` keeps `wrapCssWidth` current when the
window resizes, so a handle is 22 px across on screen at any zoom and for any photo.

## Rejected

- A separate zoomed overview/minimap: the `Reset` button returns to the whole photo and the
  wheel zooms back out about the cursor, so a second live view is a second source of truth for
  the same transform.
- An HTML `<canvas>` re-render of the photo: it would recompute the downsample on every wheel
  tick. A CSS transform on the existing `<img>` is composited by the browser and costs nothing.
- `touch-action: pinch-zoom` with a two-finger gesture: left for a touch pass; the frame keeps
  `touch-action: none` so a one-finger drag pans instead of scrolling the page.
