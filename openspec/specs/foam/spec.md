# foam Specification

## Purpose

Plan a 1:1 drawer foam panel from the stored tool outlines for a measured drawer, and hand
back what to print and what to cut: a printable SVG page with a print-scale check strip and a
millimetre DXF cut file (panel, pockets, labels) plus the manifest of what was placed.

## Requirements

### Requirement: A drawer foam cut sheet is planned from the tool library

`POST /api/foam/sheet` MUST plan a 1:1 drawer foam panel from the stored tools: the drawer
width and height, foam thickness, fit clearance and minimum web, with an optional tool id
list (empty = every traced tool). It MUST return the manifest JSON (drawer, panel, page,
rulers, pockets with rotation, bbox, size and area). The legacy shelf rule applies: input
order, quarter turns 0 then 90, the web kept between pockets and to the panel edge.

#### Scenario: Three tools make three pockets

- **WHEN** the library holds the three fixture tools (100×40, 180×30, 60×60 mm) and the sheet
  is asked for a 500×400 mm drawer with 0.4 mm clearance and a 5 mm web
- **THEN** the manifest lists three pockets, `page` is `{width: 500, height: 422, panel_y: 22,
  check_strip_mm: 22}` and `rulers` lists lengths 100.0 and 76.2 mm

#### Scenario: The clearance expands the pocket

- **WHEN** a 100×40 mm tool is planned with 0.4 mm clearance
- **THEN** its pocket is 100.8 × 40.8 mm within 0.01 mm

#### Scenario: The web is respected

- **WHEN** the pockets are planned with a 5 mm web
- **THEN** every pocket lies inside the panel minus the web and every pair is at least 5 mm
  apart

#### Scenario: A tool too large is refused by name

- **WHEN** a 600 mm tool is planned in a 500×400 mm drawer
- **THEN** the response is a 409 naming the tool and both sizes

#### Scenario: No tools yet

- **WHEN** the library has no traced tools and a sheet is asked for
- **THEN** the response is a 409 saying there are no traced tools to place

### Requirement: The sheet SVG is a printable page with a check strip

`POST /api/foam/sheet.svg` MUST return a page 22 mm taller than the drawer with the panel at
the top, carrying a 100 mm ruler, a 3 in (76.2 mm) ruler and the instruction to print at
100 %; the 100 mm bar MUST be ticked every millimetre with long ticks every 10 mm.

#### Scenario: The 100 mm ruler is exact

- **WHEN** the SVG is written for a 500×400 mm drawer
- **THEN** it is `500.0000mm` wide and `422.0000mm` tall, the line with id `ruler-100mm`
  spans 100 mm and the instruction text contains `PRINT AT 100%`

### Requirement: The sheet DXF is a millimetre cut file

`POST /api/foam/sheet.dxf` MUST return a millimetre DXF (R2010) whose layers are only
`panel`, `pocket` and `label`: one closed panel rectangle of the drawer size, one closed
polyline per pocket and hole, and one label per pocket — and no ruler line.

#### Scenario: The cut file has no rulers

- **WHEN** the DXF is read
- **THEN** it has one `panel` LWPOLYLINE spanning 500 × 400 mm, three `pocket` polylines,
  three `label` TEXT entities and no ruler line

#### Scenario: Two runs agree

- **WHEN** the same sheet is planned twice
- **THEN** the two DXF bodies, SVG bodies and manifests are identical

### Requirement: The UI plans and downloads the sheet

The app MUST offer a Foam view, reachable from the home bar and from the header stops once a
tool exists, carrying the drawer width and height, foam thickness, clearance, minimum web, a
tool pick (all or chosen), a Generate button, the planned summary and Download DXF / Download
SVG links; a refusal MUST show its message.

#### Scenario: The home bar opens the sheet

- **WHEN** the library has at least one tool
- **THEN** the home bar shows "Foam cut sheet" and pressing it opens the Foam view

#### Scenario: Generate shows the summary and the two files

- **WHEN** the user presses Generate
- **THEN** the summary lists the pockets and page, and the DXF and SVG download links appear

#### Scenario: A refusal is shown

- **WHEN** a tool is too large for the drawer
- **THEN** the message names the tool and both sizes
