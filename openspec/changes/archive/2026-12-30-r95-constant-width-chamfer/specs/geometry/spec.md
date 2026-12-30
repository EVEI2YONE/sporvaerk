## MODIFIED Requirements

### Requirement: A pocket and its finger holes are bevelled at the top face

A bin with `cutout_chamfer > 0` MUST cut a tapered bevel around every pocket and every finger
hole, from the top face down to the feature's own outline, of the same width all the way
round: the feature's cross-section offset outward by the bevel width at the top face, tapering
to the outline at the bevel's floor. The width MUST be clamped to `pocket_depth - 1` per
feature.

#### Scenario: A bevel is a bounded wedge that grows with the width

- **WHEN** a 42 × 24 pocket in a 2×1×4 bin (magnets off, lip off, cutout depth 20) is cut
  with chamfer 0.5, 1.0, 2.0 and 4.0 mm
- **THEN** each bevel grows with the width, stays under the wedge bound around the pocket's
  perimeter, and the bin stays watertight

#### Scenario: A bevel cannot punch through a shallow pocket

- **WHEN** a 1.6 mm pocket is asked for a 2 mm chamfer, or a 20 mm pocket for a 30 mm one
- **THEN** the bevel is cut at 0.6 mm, and the 30 mm request is identical to 19 mm

#### Scenario: A bevel is the same width all the way round an outline

- **WHEN** an L-shaped outline (a 60 × 10 arm on a 20 × 20 leg) is bevelled at 2 mm
- **THEN** the bevel's top opening is the outline offset by 2 mm (1120 mm2, not the 1024 mm2 an
  affine scale gives) and its floor is the outline itself (800 mm2)
