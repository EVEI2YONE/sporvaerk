# tools Specification

## Purpose
Stored tools and the path from a tool to a printable bin: the traced outline and profile
frame on the tool, the auto-size and placement rules, the clearance-grown pocket, and the
API endpoint that turns a stored tool into a binary STL bin.

## Requirements

### Requirement: A tool carries its traced outline and its profile frame

A tool MUST store its outline (millimetres, centred on the tool's own origin) and, when it
has a thickness profile, the profile's axis and depth step. A database written by the
previous schema MUST migrate to this one without losing its tools.

#### Scenario: The outline and profile meta round-trip

- **WHEN** a tool is created with a 40 × 20 outline and given a profile with axis 15° and step
  0.1 mm
- **THEN** reading the tool returns the same outline, axis and step, and setting the meta on
  a missing tool is `NotFound`

#### Scenario: An older store migrates

- **WHEN** a version-1 database with one tool is opened
- **THEN** it is at the current migration, the tool is still listed, and its outline is empty
  with no profile meta

### Requirement: A tool's pocket is centred, clearance-grown and depth-banded

The bridge MUST shift the outline so its bounding-box centre sits at the bin's centre, grow it
by the fit clearance with a miter join (largest component), attach the placement's depth
(its override, else the tool's thickness) and re-express the profile's stations as fractions of
the outline's own extent, the axis turned by the placement rotation. The resulting bin MUST be
watertight and match the legacy generator's volume.

#### Scenario: The bridged bin matches the legacy generator

- **WHEN** a 40 × 20 outline is placed in a 2×1×4 bin (no magnets, no lip), clearance 1 mm,
  cutout depth 20 mm
- **THEN** the pocket spans 21…63 × 10…32 mm, the bin volume is 75346.2938 mm³ (±0.05) and the
  mesh is watertight

#### Scenario: A stored profile becomes fractions

- **WHEN** a profile with stations at u = −20 and u = +20 on a 40 mm outline is bridged
- **THEN** its stations are f = 0 and f = 1 with their thicknesses, `t_max` is the largest, and
  a 90° placement rotation turns the axis without changing the fractions

### Requirement: The API builds a bin for a stored tool

`POST /api/tools/{id}/bin` MUST auto-size any omitted grid field from the tool's outline,
centre the tool, grow its pocket by the clearance (default 1 mm) and return a binary STL with
`x-sporvaerk-grid` beside volume, triangles and watertightness. A tool without an outline MUST
be refused with 409.

#### Scenario: A stored tool becomes an auto-sized bin

- **WHEN** a 40 × 20 outline tool with thickness 20 mm is asked for its bin
- **THEN** the response is `model/stl`, watertight, grid `2x1`, and the body is a binary STL

#### Scenario: A tool without an outline is refused

- **WHEN** the bin is asked for a tool created with no outline
- **THEN** the response is 409

### Requirement: A bin is auto-sized from its tool in whole cells

`sporvaerk-core` MUST size a grid from an outline's bounding box in whole cells only: `need =
span + 2·inset + 2·pre + 0.5 mm`, cells `max(1, ceil(need / 42))`, never above 25 units per
axis or 100 cells. A fractional `grid_x` or `grid_y` MUST be refused with 409. The interior
inset MUST be the wall thickness, or the stacking lip's 2.6 mm reach when the bin has a lip.

#### Scenario: Whole-cell sizing

- **WHEN** `auto_size` is given 42×22 mm with a 1.6 mm inset, and again 35×20
- **THEN** the grids are 2×1 and 1×1; an 11×10 grid does not fit and 25.5×1 is refused
