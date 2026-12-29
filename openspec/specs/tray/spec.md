# tray Specification

## Purpose

Turn the tool library into a printable Gridfinity tray, and back into a 1:1 shadow-foam cut
sheet: size the smallest bin that holds the buffered outlines, build it solid with the
stacking lip and every pocket cut to the tool depth, and read that tray back as the foam
sheet format (panel = the bin outer footprint, pockets at the tray positions, cut depth and
base recorded).

## Requirements

### Requirement: A Gridfinity tray is planned from the tool library

`POST /api/tray/manifest` MUST place the stored tools in the smallest Gridfinity bin whose
interior holds every buffered outline with the web kept — smallest by cell area — and MUST
return the binding manifest: the bin's cells, height units, outer size and height, the
parameters and every pocket's bbox, centre, rotation, area and hole count.

#### Scenario: A 100×40 outline picks a 2×3 bin turned 90 degrees

- **WHEN** a 100 × 40 mm outline is planned with 0.4 mm clearance, 5 mm web and a 2.6 mm margin
- **THEN** the manifest's `bin.cells` is `[2, 3]`, the pocket's `rotation_deg` is 90 and the
  outer size is 83.5 × 125.5 mm (42·n − 0.5 per side)

#### Scenario: Two tools share a bin

- **WHEN** two 60×30 mm outlines are planned
- **THEN** both pockets are in one bin and its cells are at most 12

#### Scenario: An empty library is refused

- **WHEN** no traced tool is available and a tray is planned
- **THEN** the request is refused saying there are no traced tools to place

### Requirement: The bin height and forced size follow the tool depth

The bin's height units MUST be `max(2, ceil((tool_depth + min_floor) / 7))`, at most 20; a
depth needing more MUST be refused. `cells` MUST force the bin size, and a bin that cannot
hold the outlines MUST be refused naming it.

#### Scenario: Height units cover depth and floor

- **WHEN** a tool depth of 12 mm with a 3 mm floor is planned
- **THEN** the bin has 3 height units (21 mm); a depth needing more than 20 units is refused

#### Scenario: A forced bin too small is refused

- **WHEN** a 200×80 mm outline is forced into a 1×1 bin
- **THEN** the request is refused with the `1x1` bin named

### Requirement: The tray exports a watertight bin and per-pocket SVGs

`POST /api/tray/stl` MUST return a watertight binary STL of the bin built with the solved
cells and height units (solid interior, stacking lip, no magnets) and every pocket cut to
the tool depth, with the proven facts in `x-sporvaerk-*` headers. `POST /api/tray/pocket/{i}`
MUST return one placed pocket as an SVG in millimetres centred on its bbox centre, its
viewBox padded by 1 mm and holes as white polygons.

#### Scenario: The STL is watertight at the outer size

- **WHEN** a 60×20 mm outline is planned in a 3×1 tray at depth 12
- **THEN** the STL is watertight and the outer size is 125.5 × 41.5 mm

#### Scenario: A pocket SVG encloses its geometry

- **WHEN** a pocket SVG is read
- **THEN** its polygon points sit strictly inside the padded viewBox and an interior ring is
  a second white polygon

### Requirement: A tray becomes a 1:1 shadow-foam cut sheet

`POST /api/tray2foam/sheet` MUST turn a tray manifest and its pocket SVGs into the foam
sheet format: a panel equal to the bin's outer footprint, every pocket at the tray's pocket
position shifted by the lip margin, and `cut.tool_depth_mm`, `cut.foam_mm` and
`cut.base_mm`.

#### Scenario: The tray becomes a foam sheet

- **WHEN** a tray built from a 100×40 outline is converted with a 30 mm foam
- **THEN** the panel equals the bin's `outer_mm`, the pocket bbox equals the tray pocket's
  bbox plus the margin within 0.001 mm and `cut` records depth 12, foam 30, base 18

#### Scenario: Foam no thicker than the pocket is refused

- **WHEN** a 12 mm foam is given for a tray whose pocket is 12 mm deep
- **THEN** the request is refused and no sheet is produced

#### Scenario: A thin base is recorded, not refused

- **WHEN** a 15 mm foam is given for a 12 mm deep pocket
- **THEN** the sheet is produced with `cut.base_mm` 3.0

#### Scenario: A manifest that disagrees with its pocket SVG is refused

- **WHEN** a pocket's `bbox_mm` no longer matches its pocket SVG
- **THEN** the request is refused naming the pocket

### Requirement: The tray foam sheet is a DXF and a printable SVG

`POST /api/tray2foam/sheet.dxf` MUST be a millimetre DXF whose `panel` layer is one closed
rectangle of the outer size and whose `pocket` layer holds one closed polyline per contour;
`/sheet.svg` MUST carry the 22 mm check strip with the 100 mm and 3 in rulers, the same
files the foam sheet format already writes.

#### Scenario: The cut file has the panel and the pocket loops

- **WHEN** the DXF for a one-hole tray sheet is read
- **THEN** it has one `panel` rectangle, one `pocket` polyline per pocket contour and no ruler

#### Scenario: The page carries the rulers

- **WHEN** the SVG is read
- **THEN** its height equals the outer height plus 22 mm and it contains `PRINT AT 100%` and
  the `ruler-100mm` line

### Requirement: The UI plans a tray and its foam sheet

The app MUST offer a Tray view, reachable from the home bar and the header stops, with the
tool depth, min floor, clearance, web and margin, a tool pick, a Plan tray button, the bin
summary, Download STL and per-pocket SVG links, then a foam thickness, a Build foam sheet
button and the sheet's DXF and SVG links; a refusal MUST show its message.

#### Scenario: The home bar opens the tray

- **WHEN** the library has at least one tool
- **THEN** the home bar shows "Gridfinity tray" and pressing it opens the Tray view

#### Scenario: Plan shows the bin and the downloads

- **WHEN** the user presses Plan tray
- **THEN** the summary names the cells, height units, outer size and pockets and the STL
  link appears

#### Scenario: The foam sheet is built from the tray

- **WHEN** the user presses Build foam sheet
- **THEN** the DXF and SVG links appear and a thin base is noted
