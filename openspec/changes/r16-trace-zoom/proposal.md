# Zoom and pan the photo in the trace step

## Why

Step 2 asks the user to put four handles on the corners of a sheet of paper and to measure a
caliper span on the tool — pixel-level work on a 2800 px photo shown at 590 px wide. Without
zoom, a corner can only be placed to ~5 px, which at 0.1 mm/px is half a millimetre of error on
every edge, and the caliper handles cannot be separated more finely than the displayed size.

## What Changes

- **Zoom and pan on the photo editor:** the wheel zooms about the cursor from 100% up to 800%
  (the image point under the cursor stays put), a drag on the photo pans, and a toolbar offers
  `−` / a percentage / `+` / `Reset`. The view is clamped so no gap appears inside the frame and
  the photo can never be zoomed below fit.
- **Handles that stay grabbable:** handle discs and stroke widths are sized in CSS pixels and
  converted through the zoom and the photo-to-wrap scale, so a handle is 22 px across at every
  zoom and for every photo resolution — a 400 px photo and an 8000 px photo look the same.
- **Pixel-accurate nudge:** a focused handle moves one image pixel per arrow key (10 with Shift),
  so a corner can be landed on the exact pixel the user means.
- **Caliper readout:** the millimetre field now shows the span the handles currently cover in
  image pixels, so the typed length can be sanity-checked against the drag before applying it.
- **Pure maths in `ui/src/lib/zoom.ts`** (clamp, zoom about a point, zoom to, pan, stage
  transform, handle sizing, nudge deltas), unit-tested.
- **Gate:** `ui-build` asserts the bundle carries the zoom hint string.

## Out of scope

- Zooming the corrected-photo overlay: that panel is a result display, not an editor.
- Touch pinch-zoom: `touch-action: none` is already set on the frame (a pinch does not scroll
  the page), but a two-pointer pinch gesture is not wired.
- Keyboard panning of the view itself: the arrow keys nudge the focused handle instead.
