# Design - r17-trace-feedback

## Two frames, and which one the result lives in

`sporvaerk-trace` reports each outline's points relative to its own bounding-box centre, with
`origin_mm` measured in the *corrected* photo (the rectified sheet, 2100 × 2970 px at 0.1 mm/px
for an A4). The original upload is 2268 × 2785 px with the sheet at an angle. The map between them
is the homography `correct_from_corners` built, not a scale — so `origin_mm / mm_per_px` is not a
pixel in the original photo.

Measured: drawing the outline at `origin_mm / mm_per_px` over the original photo put the ring
off the tool by tens of millimetres and warped (the first attempt, discarded).

So the result is drawn where it is exact: over the corrected photo. Rather than adding a second
image below the editor, the editor's own pane swaps to it and offers two tabs — **Result** (the
corrected photo and the outline) and **Adjust the scale** (the original photo with the handles,
zoom and pan preserved, because the pane is the same component and the zoom state is untouched
while a trace is showing). The default after a trace is Result.

## Why the picker moved up

The candidate list is what decides which outline becomes the tool, and it used to sit under the
editor: at 1000 px window height its first row was at 1159 px. It now sits in the controls
column, directly under the trace button, the status line and the `Apply` controls — a column the
user is already looking at while clicking the trace button.

## Default pick: the largest candidate

`largestOutline` picks the candidate with the largest bounding-box area. A mask can return a
small stray component (the R14 fixture returned a 7.7 × 7.7 mm speck beside a 96.1 × 138.2 mm
tool); picking index 0 picked whatever came first.

## Timing

The API does not report a duration (it answers once at the end), so the UI measures
`performance.now()` around the `ontrace` call and shows it beside the model and candidate
count — the only feedback the user gets during a 28 s BiRefNet run is the button's own text, so
a number that confirms the work happened directly answers "does it even work".

## Rejected

- Moving the whole result panel above the photo: it pushes the handles off screen, and a second
  copy of the image (original + corrected side by side) which is more content to scan, not less.
- A toast: it disappears; the numbers and the candidate list are what the next step needs.
- A skeleton/spinner: the button already says "Tracing…" while the request is in flight, and a
  spinner beside it adds nothing once the status line reports the duration.
