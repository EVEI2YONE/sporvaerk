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

### Requirement: A traced outline is smoothed before the clearance is grown

An outline MAY be smoothed: the ring reduced by Douglas-Peucker at `0.3 + level * 1.2` mm,
Chaikin-subdivided three times with corner influence bounded to 2 mm, then cleaned at
0.05 mm; the fit clearance MUST be grown after that, never before. The smoothing MUST be
selectable (default smoothed, level 0.5), and a ring of 8 points or fewer MUST be left alone.

#### Scenario: The smoothed rectangle is the legacy ring

- **WHEN** the 40 × 20 outline is smoothed at level 0.5
- **THEN** the ring has 16 points and matches the legacy generator's 16 points (each within
  1e-3)

#### Scenario: The smoothed bin matches the legacy generator

- **WHEN** the 40 × 20 outline is placed in a 2×1×4 bin with the defaults (lip + magnets),
  clearance 1
- **THEN** the pocket has area 920.9128 mm², the bin is 76515.085452 mm³ (±0.01) and the
  mesh is watertight

#### Scenario: Smoothing is a choice

- **WHEN** a tool is created with `smoothed: false`
- **THEN** its pocket is the exact 42 × 22 clearance-grown outline (bin 76453.3414 mm³) and
  the smoothed tool's bin is strictly larger (the rounded corners cut less)

#### Scenario: The tolerance follows the level, not the tool

- **WHEN** `smooth_epsilon` is evaluated at 0, 0.5, 1, −1 and 5
- **THEN** it is 0.3, 0.9, 1.5, 0.3 and 1.5 mm

### Requirement: Several tools nest into one bin the auto-size rule packs them into

`nest_placed_tools` MUST place each tool's pocket in the smallest grid the auto-size rule
allows: largest pocket first, the four quarter turns tried, contact positions and a 2 mm
lattice scanned, a 0.1 mm polish, the layout centred in the grid, and no two pockets closer
than the padding (a candidate is rejected when its footprint — the pocket grown by half the
padding — intersects a placed footprint). Results MUST come back in input order with the
quarter turn each was placed at.

#### Scenario: Two tools match the legacy layout

- **WHEN** two 40 × 20 outlines (clearance 1, padding 0, inset 1.6) are nested
- **THEN** the grid is 3 × 1, both tools are at rotation 0, and their pockets span
  63.005..105.005 and 20.995..62.995 mm in x and 10..32 mm in y

#### Scenario: Padding is honoured

- **WHEN** the same tools are nested with 2 mm padding
- **THEN** each pocket grown by 1 mm still does not intersect the other

#### Scenario: Every pocket stays inside the grid

- **WHEN** three 40 × 20 tools are nested
- **THEN** every pocket vertex lies inside the grid and no result is missing

#### Scenario: The smallest cell count wins

- **WHEN** one 60 × 12 tool is nested
- **THEN** it stays at rotation 0 in a 2 × 1 grid (a turn would not reduce the cell count)

### Requirement: The API nests stored tools into one bin

`POST /api/bins/nest` MUST accept a list of stored tool ids and the bin options, nest their
outlines, build the bin and return a binary STL with `x-sporvaerk-grid` and
`x-sporvaerk-rotations`. An empty list or a tool without an outline MUST be refused with 409.

#### Scenario: Two stored tools nest into a 3 × 1 bin

- **WHEN** two stored 40 × 20 outlined tools are nested
- **THEN** the response is `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight, with a
  binary STL body

#### Scenario: Nothing to nest is refused

- **WHEN** the list is empty, or a tool has no outline
- **THEN** the response is 409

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
