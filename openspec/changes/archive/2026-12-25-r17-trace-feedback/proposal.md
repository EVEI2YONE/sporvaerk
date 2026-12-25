# Show the trace result where the user is looking

## Why

A trace takes 0.8–30 s. When it landed, the result panel — the corrected photo with the outline,
and the candidate list — was appended *below* the editor, below the fold. Measured in a
1440 × 1000 window on the user's own photo: the result heading sat at 993 px, its contents off
screen. All the user saw was the button flip from "Tracing…" back to "Trace the tool". Reported
as "nothing happens after it has traced. No UI change whatsoever" — while the backend was
answering correctly (verified: upload 201, corners on the sheet, 0.1 mm/px, isnet 37-point
outline 60.4 × 198.5 mm in 1.1 s, birefnet in ~28 s).

An intermediate attempt — drawing the outline on the *original* photo — was wrong and was
dropped: the outline lives in the rectified frame, and a corrected-photo millimetre does not map
to an original-photo pixel by a scale factor (the correction is a homography). The overlay
visibly missed the tool.

## What Changes

- **The editor pane shows the result.** Once a trace lands the pane switches to the corrected
  (rectified) photo with the picked outline drawn over it, in the frame the outline was traced
  in — the blue ring hugs the tool. Two tabs above it, **Result** and **Adjust the scale**, let
  the user go back to the handles (with their zoom and pan intact) without losing the result.
- **The candidate list sits with the controls**, under the trace button and the status line,
  instead of below the editor, so the pick is on the same screen as the image.
- **The status line reports the trace**: model, candidate count and duration.
- **The largest candidate is picked by default**, not the first one returned (a stray speck can
  come back before the tool).

## Out of scope

- Streaming progress from the model: the backend traces in a blocking call and answers once.
- A progress bar.
- Placing the outline on the *original* photo: rejected above (different frames).
