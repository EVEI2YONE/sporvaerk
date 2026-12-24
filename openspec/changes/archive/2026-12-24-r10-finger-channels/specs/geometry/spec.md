# geometry spec delta — r10

## ADDED Requirements

### Requirement: A finger channel is a bin-level scoop clipped to the interior

A `BinSpec` MAY carry `channels` (bin-space millimetres). Each channel MUST be cut with the
same seven cutters as a finger hole, whether or not the bin holds tools, and MUST be clipped
to the bin interior prism so it never breaches the wall.

#### Scenario: A channel cuts an empty bin

- **WHEN** a 2×1×4 bin (magnets off, lip off, cutout depth 20) carries a radius-5 drill
  channel at its centre
- **THEN** the bin volume is 92256.085027 mm³ and watertight

#### Scenario: A channel in the wall margin is clipped

- **WHEN** the same drill sits at x = 2 (inside the wall keep-out)
- **THEN** the cut stops at the interior and the bin is 93011.178864 mm³ and watertight

#### Scenario: The channel shapes match the legacy generator

- **WHEN** a stadium 24 × 10, a rectangle 12 × 8 and a ball dish r6 are cut as channels
- **THEN** the bins are 89473.336336, 91905.770606 and 92927.286859 mm³

### Requirement: A channel's top edge is bevelled and clipped

A channel MUST be bevelled by `cutout_chamfer` like a finger hole and its bevel MUST be
clipped to the interior.

#### Scenario: A bevelled channel matches the legacy generator

- **WHEN** a radius-5 drill channel is cut with a 0.8 mm chamfer
- **THEN** the bin volume is 92245.640536 mm³ and watertight

### Requirement: A channel's centre is clamped into the wall keep-out

A channel's footprint MUST be its radius for a circle or a drill, and the rotated box of its
width × height for the rectangular family (2 × radius when unset). Its centre MUST be
clamped into `[margin + half, extent − margin − half]` where `margin` is
`inset + clearance + padding`; a channel larger than the keep-out MUST be centred.

#### Scenario: A dragged channel is pulled back

- **WHEN** a 5 mm half-extent channel is clamped in a 2×1 bin with margin 2.6
- **THEN** the x bounds are 7.6 and 76.4, a centre of 2 snaps to 7.6, and a channel larger
  than the keep-out centres at 42
