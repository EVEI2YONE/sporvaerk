## ADDED Requirements

### Requirement: The drawer's parameters are sliders and switches that fill its width

The drawer MUST lay each group's parameters in a wrapping row that fills it before stacking.
Each numeric parameter MUST be a slider beside its typed field, carrying `data-testid`
`<field>-slider`: height units (1–20, step 1), cutout depth (5 mm to API's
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
