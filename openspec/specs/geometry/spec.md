# geometry Specification

## Purpose
The bin geometry engine: a Gridfinity shell (base units, wall, stacking lip, magnet holes)
with cut pockets and depth-banded pockets, built with the pure-Rust manifold kernel and
served as a binary STL, proven against the volumes of the legacy Python generator.

## Requirements

### Requirement: A bin is a Gridfinity shell with cut pockets

`sporvaerk-geom` MUST build a Gridfinity bin from a `BinSpec` and a list of pockets: base
units per grid cell, a wall body to `height_units × 7 mm`, an optional stacking lip, optional
magnet holes, and one cut pocket per outline at its resolved depth (an explicit override, else
the bin's cutout depth, floored at 5 mm and capped at `wall_top_z − 4.75 − 2`). The result
MUST be a valid manifold (`status` `NoError`) and its mesh watertight.

#### Scenario: The shell matches the legacy generator

- **WHEN** a 2×1×4 bin is built with no magnets and no lip
- **THEN** its volume is 93826.2506 mm³ (±0.01), it has 1204 triangles, and its bounds are
  −41.75…41.75 × −20.75…20.75 × 0…28 mm

#### Scenario: The lip and magnets match the legacy generator

- **WHEN** the same bin is built with the stacking lip and magnet holes
- **THEN** its volume is 94933.3414 mm³ (±0.05) and its top is at z = 32.4 mm

#### Scenario: A flat pocket removes exactly its prism

- **WHEN** a 40 × 20 mm pocket at layout (42, 21) is cut at the 20 mm cutout depth
- **THEN** the volume is 93826.250598 − 16000 = 77826.250598 mm³ (±1e-4) and the mesh is
  watertight. (The legacy generator reported 77826.2938: its cross-section area carries a
  float32 bias of 0.0432 mm²·depth/20, verified at every pocket footprint, so the exact
  prism is the oracle for cuts.)

#### Scenario: A depth override caps the pocket

- **WHEN** the same pocket carries a 10 mm depth override
- **THEN** the volume is 93826.250598 − 8000 = 85826.250598 mm³ (±1e-4)

#### Scenario: A pocket cut is exact at any size and depth

- **WHEN** pockets of 42 × 22 and 20 × 10 mm are cut at 20, 10 and 5 mm
- **THEN** each removes exactly w·h·depth mm³ (|diff| < 1e-6): 18480, 9240, 4620 and 4000

### Requirement: A profiled pocket is cut in depth bands

A pocket with a `DepthProfile` MUST be cut as one prism per depth band, each band spanning
the outline between two positions along the profile axis (the axis negated in the solid's
mirrored-y frame), the depth of each band `min(ceiling, max(5, quantise((t_max + t)/2)))`.
The union of the bands is the pocket; a profile that collapses to the flat depth MUST cut
one flat pocket.

#### Scenario: A 20 mm → 8 mm tool is banded

- **WHEN** the 40 × 20 mm pocket carries a profile along x with stations f = 0 at 20 mm and
  f = 1 at 8 mm, step 0.1 mm, t_max 20 mm
- **THEN** the depth runs 20 → 14 mm (the rule is `(t_max + t)/2`), mean 17 mm, the bin volume
  is 93826.250598 − 40·20·17 = 80226.250598 mm³ (±1e-4) and the mesh is watertight

#### Scenario: Band rules are pure rules

- **WHEN** `sporvaerk-core::depth_bands` is given stations at 0, 50 and 100 mm with
  thicknesses 33, 13 and 13 mm at step 2 mm
- **THEN** two bands are produced: 34 mm from −25 to 25 mm and 24 mm from 25 to 125 mm

### Requirement: A pocket outline's winding is normalised after the y-mirror

The layout frame is y-down and the solid frame is y-up, so every pocket ring arrives with
flipped winding. Before the section is built under the Positive fill rule, the outer ring
MUST be counter-clockwise and each hole clockwise.

#### Scenario: Removing the normalisation breaks the pockets

- **WHEN** the winding normalisation is removed from `pocket_section`
- **THEN** the three pocket parity tests fail (the section is empty and the bin keeps its
  uncut volume)

### Requirement: The API generates a bin as a binary STL

`POST /api/bins/generate` MUST accept a `BinSpec` plus `pockets`, build the solid and return
a binary STL (`content-type: model/stl`) with headers `x-sporvaerk-volume-mm3`,
`x-sporvaerk-triangles` and `x-sporvaerk-watertight`. A non-positive `grid_x`, `grid_y` or
`height_units` MUST be refused with 409. The STL MUST be exactly `84 + 50·n` bytes for `n`
triangles and carry a header naming `sporvaerk`.

#### Scenario: A generated bin is served as STL

- **WHEN** the API is asked for a 2×1×4 bin with a 40 × 20 mm pocket
- **THEN** the response is `model/stl`, watertight `true`, volume 77826.2938 mm³, and the
  body is a binary STL whose triangle count matches the header

#### Scenario: The packaged binary generates the same bin

- **WHEN** `checks.backend-smoke` posts the same spec to the packaged `sporvaerk` binary
- **THEN** the volume is 77826.2938 mm³ (±0.05), watertight is `true` and the STL size is
  `84 + 50·n`
