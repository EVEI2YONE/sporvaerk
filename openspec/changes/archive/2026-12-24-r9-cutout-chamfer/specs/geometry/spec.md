# geometry spec delta — r9

## ADDED Requirements

### Requirement: A pocket and its finger holes are bevelled at the top face

A bin with `cutout_chamfer > 0` MUST cut a tapered bevel around every pocket and every finger
hole, from the top face down to the feature's own outline, with the bevel width clamped to
`pocket_depth - 1` per feature.

#### Scenario: The bevel matches the legacy generator

- **WHEN** a 42 × 24 pocket in a 2×1×4 bin (magnets off, lip off, cutout depth 20) is cut
  with chamfer 0.5, 0.8, 1.0, 2.0 and 5.0 mm
- **THEN** the bevel removes 15.846432, 41.120139, 64.673246, 265.286543 and 1762.804263 mm³
  (1e-3 absolute, 1e-5 relative at 5 mm) and the bin stays watertight

#### Scenario: A bevel cannot punch through a shallow pocket

- **WHEN** a 1.6 mm pocket is asked for a 2 mm chamfer, or a 20 mm pocket for a 30 mm one
- **THEN** the bevel is cut at 0.6 mm, and the 30 mm request is identical to 19 mm

### Requirement: A finger-hole bevel sits on the hole's own outline

A finger hole's bevel MUST be the frustum of its outline: the plan outline for the flat
shapes, the **dish rim** radius for a ball dish, the hole radius for a drill.

#### Scenario: The drill and dish bevels match the legacy generator

- **WHEN** a radius-3 drill and a radius-6 ball dish are bevelled at 0.8 mm
- **THEN** their bevels are 43.788318 and 40.847263 mm³, the legacy values

#### Scenario: No pockets, no bevel

- **WHEN** a bin with no pockets is built with a 2 mm chamfer
- **THEN** its volume equals the unchamfered shell
