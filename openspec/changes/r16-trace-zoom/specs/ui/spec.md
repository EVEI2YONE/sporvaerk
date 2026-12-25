# ui Specification

## ADDED Requirements

### Requirement: The trace step zooms and pans the photo

The Trace step MUST let the user zoom the uploaded photo about the cursor with the wheel, from
fit (100%) up to 800%, pan it by dragging, and reset to fit, with the current zoom shown as a
percentage and the view clamped so no gap appears inside the frame. Zooming about a point MUST
leave the image point under it stationary.

#### Scenario: Zooming about the cursor keeps the image point under it still

- **WHEN** the photo is at 100% and the wheel zooms 2× about a point 150 × 200 CSS px from the
  frame's top-left of a 600 × 800 frame
- **THEN** the transform is `translate(-150px, -200px) scale(2)` and the image point under that
  position is unchanged

#### Scenario: The zoom is clamped to 100%–800%

- **WHEN** the user zooms out below fit, or in past the ceiling
- **THEN** the scale stops at 1 and 8 respectively, and at 100% the transform is the identity

#### Scenario: Panning stops at the content edges

- **WHEN** the view is panned past an edge of the photo at any zoom
- **THEN** the transform stops with that edge flush to the frame, never showing a gap

#### Scenario: A handle drag does not pan the photo

- **WHEN** a press lands on a drag handle and moves
- **THEN** the handle follows the pointer and the view transform does not change

### Requirement: Handles keep their on-screen size under zoom and resolution

The drag handles and the outlining strokes in the trace editor MUST be drawn at a constant size
in CSS pixels: the same at every zoom level and for a photo of any pixel width.

#### Scenario: A handle is the same size at 100% and at 400%

- **WHEN** the view is zoomed to 400%
- **THEN** the handle's on-screen diameter is unchanged from 100%

#### Scenario: A low-resolution and a high-resolution photo look the same

- **WHEN** a 800 px wide photo and an 8000 px wide photo are shown in the same frame
- **THEN** a handle's image-pixel radius compensates so its drawn size is equal

#### Scenario: A corner is nudged one image pixel at a time

- **WHEN** a handle has focus and an arrow key is pressed
- **THEN** it moves exactly one image pixel in that direction, or ten with Shift held

### Requirement: The caliper scale shows its span

In the caliper scale path the step MUST show the distance the two handles currently cover in
image pixels, and MUST post the two points and the typed millimetre length to
`/reference` unchanged.

#### Scenario: The span is reported before applying

- **WHEN** the caliper handles sit 1200 image pixels apart
- **THEN** the panel reports that span in pixels beside the millimetre field

#### Scenario: The span does not decide the scale

- **WHEN** the user applies the caliper scale
- **THEN** the posted length is the millimetre value typed, and the scale shown is the API's
  `mm_per_px`, not a value computed in the browser
