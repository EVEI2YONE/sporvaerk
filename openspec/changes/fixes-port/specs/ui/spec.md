## MODIFIED Requirements

### Requirement: The drawer's parameters are sliders and switches that fill its width

The drawer MUST lay each group's parameters in a wrapping row that fills it before stacking.
Each numeric parameter MUST be a slider beside its typed field, carrying `data-testid`
`<field>-slider`: height units (2–20, step 1), cutout depth (5 mm to API's
`x-sporvaerk-max-depth-mm` ceiling, step 0.25), clearance (0–5 mm, step 0.05), top chamfer
(0–5 mm, step 0.25). Stacking lip and magnets MUST be `role="switch"` switches.

#### Scenario: A slider and its field hold one value

- **WHEN** the user drags the Height units slider to 6
- **THEN** the Height units field reads 6 and the Dimensions summary reads `6 u · grid fits on generate`

#### Scenario: The depth slider stops at the API's ceiling

- **WHEN** a bin answer carries `x-sporvaerk-max-depth-mm` 21.2500
- **THEN** the Cutout depth slider spans 5 to 21.25 mm, and typing 30 into its field leaves the field at 30 with the thumb clamped to 21.25

#### Scenario: A switch toggles a base option

- **WHEN** the user clicks the magnets switch
- **THEN** it is unchecked (`role="switch"`) and the Base summary reads `stacking lip · no magnets`

## ADDED Requirements

### Requirement: The scale step says when no paper is found

With no sheet detected and nothing scaled, the scale step MUST open on Caliper measure and say so.

#### Scenario: A white background

- **WHEN** a photo whose background is white to all four sides is uploaded
- **THEN** the step opens on Caliper measure with the "No paper found" notice

### Requirement: The 3D view refits when the model changes size

The camera MUST refit when the model's radius differs from the one it was fitted to.

#### Scenario: A bin grows

- **WHEN** a rebuild gives a larger bin
- **THEN** the whole bin is in view

### Requirement: A chamfer must be a number

The bin view MUST refuse a chamfer that is not a number of 0 or more, with a message.

#### Scenario: Letters in the chamfer field

- **WHEN** the chamfer field holds `abc`
- **THEN** no request is posted and the message names the chamfer

### Requirement: A channel can be turned on the plane

A channel that has a direction (every shape but circle and cylinder) MUST carry a turn handle
(`data-testid` `channel-rotate-<i>`): a drag turns it to any angle, snapped near a quarter turn
unless Shift is held, and a click turns it 90 degrees. The reset handles MUST NOT look like a
turn handle.

#### Scenario: A click turns a channel a quarter

- **WHEN** the user presses a channel's turn handle without dragging
- **THEN** the posted channel keeps its centre, clamped, and its rotation grows by 90
