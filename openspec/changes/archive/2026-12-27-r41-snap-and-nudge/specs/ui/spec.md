## ADDED Requirements

### Requirement: A dropped tool snaps to the chosen step

The board bar MUST offer a Snap select (Off, 1 mm, 5 mm). With a step chosen, a dropped tool
MUST have both axes snapped to that step and then clamped to the inset keep-out, so the clamp
wins at the wall. Snap Off MUST leave the released value free. A placement adopted from
`x-sporvaerk-placements` MUST NOT be snapped.

#### Scenario: A drop with 5 mm snap lands on the step

- **WHEN** Snap is 5 mm and the user drags a tool so its centre would land at 73.2, 86.4 mm
- **THEN** the posted placement is 75, 85 mm and the pocket is drawn there

#### Scenario: Snap Off leaves the value free

- **WHEN** Snap is Off and the user drops a tool at 67.84, 85.32 mm
- **THEN** the posted placement is 67.84, 85.32 mm

#### Scenario: The clamp has the last word at the wall

- **WHEN** a 5 mm snap puts a 95.2 mm wide tool past the interior's right edge
- **THEN** the posted centre is the keep-out's value for that tool, not the nearest
  multiple of 5

### Requirement: Arrow keys nudge the focused placed tool

With a placed tool's pocket focused, the arrow keys MUST move it 0.5 mm, or 2 mm with Shift,
in the board's y-down frame, clamped to the inset keep-out. A key that is not an arrow MUST
change nothing, and arrows typed into a text or number field MUST NOT move any tool.

#### Scenario: ArrowRight moves the tool 0.5 mm

- **WHEN** a tool at 67.84, 85.32 mm has focus and the user presses ArrowRight
- **THEN** its centre is 68.34, 85.32 mm and the pocket is redrawn there

#### Scenario: Shift doubles the step to 2 mm

- **WHEN** the user presses Shift+ArrowUp on a focused tool
- **THEN** its centre moves 2 mm in −y

#### Scenario: An input keeps its arrows

- **WHEN** the Height units field has focus and the user presses ArrowRight
- **THEN** no tool moves and no bin request is made

### Requirement: A nudge burst lands as one request

A burst of nudges MUST coalesce into one `keep` request about 300 ms after the last key. Any
other board action (drag, turn, add, remove, Fit grid) MUST flush the pending burst first.

#### Scenario: Five presses are one POST

- **WHEN** the user presses ArrowLeft five times quickly on a focused tool
- **THEN** one request naming the grid is made, its placement 2.5 mm left of where the burst
  started

#### Scenario: A drag flushes the burst

- **WHEN** a nudge is pending and the user drags the tool
- **THEN** the drag's own placement is posted, not the earlier burst
