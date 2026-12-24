# ui spec delta — r12

## ADDED Requirements

### Requirement: A tool's outline can be attached from the UI

`POST /api/tools/{id}/outline` MUST store a traced outline (millimetres, the tool's own
frame) on a stored tool; `[]` clears it; one or two points MUST be refused with 409. The UI
MUST offer an outline box that parses JSON `{x, y}` / `[x, y]` / `{points}` or one "x y"
per line and saves it.

#### Scenario: A bare tool becomes bin-able from the UI

- **WHEN** a tool is created with no outline and then given a 40 × 20 outline
- **THEN** the outline is stored (4 points), `POST /api/tools/{id}/bin` answers a watertight
  `2x1` bin, and an outline of fewer than three points answers 409

#### Scenario: The parser refuses what it cannot read

- **WHEN** the outline box is given "broken", or two points, or a JSON point without numbers
- **THEN** the form reports the line or point that was wrong and saves nothing

### Requirement: The UI generates a bin and shows what the API proved

The UI MUST let the user generate the selected tool's bin with height units, cutout depth,
top chamfer, stacking lip and magnets; MUST show the volume, triangle count, grid and
watertightness from the response headers; MUST offer the STL for download; and MUST render
the same mesh in 3D. It MUST NOT compute any of those values itself.

#### Scenario: Generate, download and look at the bin

- **WHEN** a tool with an outline generates a bin
- **THEN** the panel shows the headers the API returned, the STL link downloads that mesh,
  and the 3D view draws it fitted to its bounding box

### Requirement: The UI ships sample outlines and a seeded demo path

The UI MUST carry real traced sample outlines (millimetres, the tool's frame) that the
create form can use, and the flake MUST expose `nix run .#demo-seed` (posting them through
the API) and `nix run .#serve` (the binary with the built SPA, flags forwarded).

#### Scenario: Seed and serve

- **WHEN** `nix run .#serve -- --port P --db D` runs and `nix run .#demo-seed -- http://127.0.0.1:P` posts
- **THEN** `/health` reports 3 tools, each with its outline, and each builds a watertight bin
