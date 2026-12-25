# ui Specification

## ADDED Requirements

### Requirement: The app is one three-step page with an always-visible step bar

The UI MUST present the trace flow as one page with three steps (Photo, Scale & trace, Bin & 3D)
and a step bar that is always visible: each step's state (done, current, upcoming), a one-line
hint of what to do now and next, and Back / Next controls. A step chip MUST be jumpable only when
every earlier step is satisfied. The tool library MUST stay a sidebar, and choosing a stored tool
MUST open its bin step.

#### Scenario: A fresh page is on step one

- **WHEN** the page opens with nothing uploaded
- **THEN** Photo is current, the hint says step 1 of 3, Next is disabled, and the later chips
  are not reachable

#### Scenario: The steps advance with the work

- **WHEN** a photo is uploaded, then an outline is traced, then a tool exists
- **THEN** Photo is done and Scale & trace is current, then Scale & trace is done and Bin & 3D is
  current, and only then is Bin & 3D reachable from its chip

#### Scenario: A stored tool opens the bin step with no photo

- **WHEN** a tool from the library is selected with nothing uploaded
- **THEN** the bin step is current, Back is disabled, and the trace chip stays unreachable

### Requirement: The trace step scales a photo two ways

The Trace step MUST offer two scale paths: four draggable paper corners with an A4 / Letter / A3 /
Tabloid choice seeded from the detected corners, and two draggable caliper handles with a
millimetre length field. Applying a scale MUST post to the matching endpoint (`/sheet` or
`/reference`), and the mm/px the UI shows MUST be the `mm_per_px` the API answered. A handle MUST
stay inside the photo.

#### Scenario: A handle cannot leave the photo

- **WHEN** a corner is dragged past an edge
- **THEN** the point is clamped to the photo's bounds

#### Scenario: The corners are sent top-left, top-right, bottom-right, bottom-left

- **WHEN** four corners are dragged in any order and the paper scale is applied
- **THEN** the posted quad is ordered TL, TR, BR, BL

#### Scenario: A caliper scale posts its two points and the typed length

- **WHEN** the caliper handles are dragged and a millimetre length is applied
- **THEN** the posted reference carries both points and that length, and the scale shown is the
  API's `mm_per_px`

### Requirement: The trace step overlays the chosen outline on the corrected photo

After a trace the UI MUST show the corrected photo with every candidate outline drawn at its
position in the sheet (its origin plus its points, holes as rings), list each candidate with its
size, and let the user pick one. The overlay's viewBox MUST be the corrected photo's size in
millimetres as the API reported it.

#### Scenario: A ring is drawn at its origin

- **WHEN** a ring of relative points has origin O
- **THEN** every vertex of its SVG path is O plus the point

#### Scenario: The overlay's viewBox is the reported photo size

- **WHEN** the trace answers `photo_mm` [210, 297]
- **THEN** the overlay SVG's viewBox is `0 0 210 297`

### Requirement: The bin step creates the tool and shows the bin in 3D

With a picked outline the Bin & 3D step MUST create the tool from that outline, generate the bin
with the backend's defaults, and show the volume, triangle count, grid and watertightness the API
reported, the STL download and the 3D view. It MUST NOT compute the volume, the grid or the depth.

#### Scenario: The traced tool's bin is reported as the API returned it

- **WHEN** the tool is created from the chosen outline and its bin is requested
- **THEN** the step shows the `x-sporvaerk-*` header values the API answered, and the download link

### Requirement: The 3D view matches the legacy bin preview

The 3D view MUST draw the bin centred and resting on a grid floor, rotated from the STL's z-up
frame, with a 30-degree edge overlay, a solid/edges toggle, Home / Top / Front / Right / Fit view
buttons, an axis gizmo, a hemisphere and a directional light, and orbit controls whose distance
limits scale with the model.

#### Scenario: The camera views are the legacy's angles

- **WHEN** a view button is pressed at fit distance d
- **THEN** Home sits at (0, 0.7d, 0.7d), Top (0, d, 0.01), Front (0, 0.01, d) and Right
  (d, 0.01, 0.01), and Fit keeps the current direction at the distance that fits the radius

#### Scenario: The orbit limits scale with the model

- **WHEN** the solid's bounding radius is r
- **THEN** the orbit minimum is 0.4r and the maximum is 8r, never below 1 mm

#### Scenario: The grid covers the model

- **WHEN** the solid's bounding radius is r
- **THEN** the grid is 10 mm cells with at least 30 divisions, growing to cover 4r
