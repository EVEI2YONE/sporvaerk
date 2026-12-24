# geometry spec delta — r8

## ADDED Requirements

### Requirement: A finger hole is cut at its resolved depth

A finger hole MUST cut at its own `depth_override`, else the placement's override, else the
bin's `cutout_depth`, clamped to `[5, wall_top_z − GF_BASE_HEIGHT − 2]`. Every shape MUST
produce a valid manifold and a watertight bin when cut.

#### Scenario: The depth falls back override → placement → bin

- **WHEN** a hole's depth is resolved with (override 12, placement 9), (none, 9), (none,
  none) at cutout depth 20, and with (1) and (99) against a 10 mm cap
- **THEN** the results are 12, 9, 20, 5 and 10 mm

#### Scenario: All seven shapes cut a valid manifold

- **WHEN** each of circle, cylinder, square, rectangle, filleted_rectangle, stadium and
  rounded_square is built with its defaults
- **THEN** every cutter is a non-empty `NoError` manifold

### Requirement: Each finger-hole shape matches the legacy generator's cut

The seven shapes MUST cut the volumes the legacy generator cut for the same specs on a
2×1×4 carrier (magnets off, lip off, cutout depth 20, shell 93826.250598 mm³): circle r10
4175.2661, cylinder r5 1570.1656, square half 5 2000.5, rectangle 12×8 1920.48, stadium
24×10 4352.9143, rounded square 12 2774.1655, filleted rectangle 12×20 4658.1326 mm³.

#### Scenario: The ball dish is a sphere cap, not a drill

- **WHEN** a `circle` hole of radius 10 is cut at depth 20
- **THEN** its dish depth is 19.5 mm (capped at `2r − 0.5`) and the cut is 4175.2661 mm³

#### Scenario: The flat shapes are extruded outlines

- **WHEN** square, rectangle, stadium, rounded square and filleted rectangle are cut
- **THEN** their cuts equal the legacy volumes to 1e-3 mm³

### Requirement: A stored finger hole rides on its tool into the bin

A tool MUST store its finger holes (its own frame); the tool→bin bridge MUST shift them with
the outline's centre shift, and the API MUST accept them on create and cut them into the bin.

#### Scenario: A stored cylinder cuts the bin

- **WHEN** a tool with a radius-3 cylinder hole is asked for its bin
- **THEN** the bin is watertight and the hole removed the 128-gon prism (≈565.8 mm³)
