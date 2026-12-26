# ui Specification

## Purpose
The front end of sporvaerk: a Svelte 5 + Vite single-page app built to static assets and
served by the `sporvaerk` binary, which holds no domain rule of its own and is proven end
to end by the gate.

## Requirements

### Requirement: The UI is a static Svelte SPA served by the backend

The front end MUST be a Svelte 5 + TypeScript + Vite single-page app under `ui/` that builds
to static assets (`index.html` and `assets/`), with no Node process in production. The
flake MUST expose those assets as `packages.ui`, built with the pinned `nodejs_24` and
`pnpm_10` from a lockfile, as its own derivation.

#### Scenario: The build produces static assets

- **WHEN** `nix build .#ui` runs
- **THEN** the output contains `index.html` and `assets/*.js`, and the JS carries the app
  shell and the API URLs (`/api/tools`)

#### Scenario: The pure helpers are unit-tested

- **WHEN** `nix build .#checks.x86_64-linux.ui-tests` runs
- **THEN** vitest passes the station parser and depth formatter tests

### Requirement: The binary serves the UI with an SPA fallback

The backend MUST accept `--ui-dir DIR` (or `SPORVAERK_UI_DIR`). With it, `GET` of a path that
names a file in DIR returns that file with a content type; a navigation path (no dot) returns
`index.html`; `/api/*` paths never return HTML and an unknown one is a JSON 404; `..` path
segments are refused. Without the flag the binary serves the API only.

#### Scenario: An asset and a navigation are both served

- **WHEN** the packaged binary runs with `--ui-dir` and the client asks for `/` and its asset
- **THEN** `/` answers `text/html` and the asset answers with a JavaScript content type

#### Scenario: An unknown API path stays JSON

- **WHEN** the client asks for `/api/nope` on the UI-serving binary
- **THEN** the status is 404 and the body is JSON, not `index.html`

#### Scenario: Traversal is refused

- **WHEN** the client asks for a path containing `..`
- **THEN** the response is 400 or 404, never a file outside the UI directory

### Requirement: The UI holds no rule of its own

The UI MUST display pocket depths from the API response and MUST NOT re-implement the
`(t_max + t(u)) / 2` depth rule or the step quantisation in TypeScript.

#### Scenario: Depths come from the backend

- **WHEN** a profile is saved from the UI with station 0 at 33 mm and station 50 at 13 mm
  and step 2 mm
- **THEN** the UI shows the depths `34.0 / 24.0 mm` that the API returned

### Requirement: The UI is proven served by the gate

`checks.backend-smoke` MUST start the packaged binary with `--ui-dir` pointing at the built
UI and assert the page is served as `text/html`, a navigation path returns the app shell, and
an unknown API path is a JSON 404.

#### Scenario: The smoke check passes on the packaged binary

- **WHEN** `nix build .#checks.x86_64-linux.backend-smoke` runs
- **THEN** its PASS line names the UI served with SPA fallback and the JSON 404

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

### Requirement: The app is one three-step page with an always-visible step bar

The UI MUST present the flow as one page with three steps — Home (the photo uploader and the
tool library), Scale & trace, and Bin & 3D — and a step bar that appears once a photo is in
play: each step's state (done, current, upcoming), a one-line hint of what to do now and
next, and Back / Next controls. A step chip MUST be jumpable only when every earlier step is
satisfied.

#### Scenario: A fresh page is on step one

- **WHEN** the page opens with nothing uploaded
- **THEN** Home is current and full width with no step bar and no sidebar, and the later
  steps are not reachable

#### Scenario: The steps advance with the work

- **WHEN** a photo is uploaded, then an outline is traced, then a tool exists
- **THEN** Home is done and Scale & trace is current, then Scale & trace is done and Bin & 3D
  is current, and only then is Bin & 3D reachable from its chip

#### Scenario: A stored tool opens the bin step with no photo

- **WHEN** a tool card on the Home library is chosen with nothing uploaded
- **THEN** the bin step is current, Back returns to Home, and the trace chip stays unreachable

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

### Requirement: The trace step zooms and pans the photo

The Trace step MUST let the user zoom the uploaded photo about the cursor with the wheel, from
fit (100%) up to 800%, pan it by dragging, and reset to fit, with the current zoom shown as a
percentage and the view clamped so no gap appears inside the frame. Zooming about a point MUST
leave the image point under it stationary.

#### Scenario: Zooming about the cursor keeps the image point under it still

- **WHEN** the photo is at 100% and the wheel zooms 2× about a point 150 × 200 CSS px from the
  frame's top-left of a 600 × 800 frame
- **THEN** the transform is `translate(-150px, -200px) scale(2)` and the image point under that
  position is unchanged

#### Scenario: The zoom is clamped to 100%–800%

- **WHEN** the user zooms out below fit, or in past the ceiling
- **THEN** the scale stops at 1 and 8 respectively, and at 100% the transform is the identity

#### Scenario: Panning stops at the content edges

- **WHEN** the view is panned past an edge of the photo at any zoom
- **THEN** the transform stops with that edge flush to the frame, never showing a gap

#### Scenario: A handle drag does not pan the photo

- **WHEN** a press lands on a drag handle and moves
- **THEN** the handle follows the pointer and the view transform does not change

### Requirement: Handles keep their on-screen size under zoom and resolution

The drag handles and the outlining strokes in the trace editor MUST be drawn at a constant size
in CSS pixels: the same at every zoom level and for a photo of any pixel width.

#### Scenario: A handle is the same size at 100% and at 400%

- **WHEN** the view is zoomed to 400%
- **THEN** the handle's on-screen diameter is unchanged from 100%

#### Scenario: A low-resolution and a high-resolution photo look the same

- **WHEN** a 800 px wide photo and an 8000 px wide photo are shown in the same frame
- **THEN** a handle's image-pixel radius compensates so its drawn size is equal

#### Scenario: A corner is nudged one image pixel at a time

- **WHEN** a handle has focus and an arrow key is pressed
- **THEN** it moves exactly one image pixel in that direction, or ten with Shift held

### Requirement: The caliper scale shows its span

In the caliper scale path the step MUST show the distance the two handles currently cover in
image pixels, and MUST post the two points and the typed millimetre length to
`/reference` unchanged.

#### Scenario: The span is reported before applying

- **WHEN** the caliper handles sit 1200 image pixels apart
- **THEN** the panel reports that span in pixels beside the millimetre field

#### Scenario: The span does not decide the scale

- **WHEN** the user applies the caliper scale
- **THEN** the posted length is the millimetre value typed, and the scale shown is the API's
  `mm_per_px`, not a value computed in the browser

### Requirement: A trace's result is shown in the editor pane

After a trace succeeds the Trace step MUST show the corrected (rectified) photo with the picked
candidate's outline drawn over it, in the outline's own frame, without the user scrolling, and
MUST let the user switch back to the scale view with the handles and zoom intact. The candidate
list MUST be in the controls column beside the pane, visible when the trace lands.

#### Scenario: The corrected photo with the outline is shown after a trace

- **WHEN** a trace answers one or more candidates
- **THEN** the editor pane shows the corrected photo with the picked outline drawn on it, and a
  Result / Adjust the scale tab pair is present with Result active

#### Scenario: The scale view comes back with its handles

- **WHEN** the user switches to Adjust the scale after a trace
- **THEN** the original photo with its handles, zoom and pan is shown again, and the trace result
  still exists

#### Scenario: The candidate list is on screen with the image

- **WHEN** the trace lands in a 1440 × 1000 window
- **THEN** the first candidate row is inside the viewport

#### Scenario: A new scale drops the stale result

- **WHEN** the user applies a sheet or caliper scale after a trace
- **THEN** the previous outline is cleared and the pane shows the original photo

### Requirement: The trace reports what it did

After a trace succeeds the Trace step MUST show beside the button the model used, the number of
candidates and the time the trace took, and MUST pick the largest candidate by default.

#### Scenario: The status names the model and the count

- **WHEN** a trace answers `n` outlines from model `m`
- **THEN** the status line names `m`, `n` candidates and a duration in seconds

#### Scenario: The largest candidate is picked

- **WHEN** a trace answers a 7.7 × 7.7 mm speck and a 96.1 × 138.2 mm tool
- **THEN** the tool is the picked candidate

#### Scenario: A failed trace shows the reason

- **WHEN** the trace request fails
- **THEN** the error is shown beside the button and no outline is drawn

### Requirement: Confirming the scale traces the tool at once

Applying a paper scale or a caliper scale MUST post the scale and then trace with the chosen
model without another click, and the action buttons MUST read as working while both run. The
trace MUST NOT start when the scale request itself fails.

#### Scenario: One click after the corners

- **WHEN** four corners are set and Apply paper scale is clicked
- **THEN** the scale is stored, the trace runs in the same action, and the candidate list, the
  mask and the outline appear

#### Scenario: A failed scale does not trace

- **WHEN** the scale request fails
- **THEN** the error is shown and no trace starts

### Requirement: The mask is drawn over the photo

The traced result view MUST lay the mask PNG over the corrected photo as a translucent accent
wash under the outline rings, and MUST offer a checkbox that hides and shows it.

#### Scenario: The mask overlay appears on the corrected photo

- **WHEN** a trace answers `mask_url`
- **THEN** the result view shows the corrected photo, the mask image over it, and the picked
  outline ring on top

#### Scenario: The mask can be hidden

- **WHEN** the show-the-mask checkbox is cleared
- **THEN** the mask image is removed from the view and the outline ring stays

### Requirement: Both the scale view and the traced result zoom and pan

The scale view and the traced result view MUST both zoom about the cursor and pan, keep
separate zoom and pan state so switching tabs is lossless, zoom by 1.15 per notch over 50 % to
2000 %, and centre the photo when zoomed below fit.

#### Scenario: Zoom survives a tab switch

- **WHEN** the result view is zoomed to 162 % and the user switches to Adjust the scale and back
- **THEN** the result view is still at 162 %, and the scale view has its own zoom untouched

#### Scenario: Zooming out below 100 % centres the photo

- **WHEN** the photo is zoomed to 50 %
- **THEN** it is centred in its frame rather than pinned to a corner

### Requirement: The trace step sets the outline's smoothing level

After a trace the Trace step MUST offer a smoothing slider over 0..1 (step 0.05, default 0.5)
and, when it is moved, MUST `POST /api/traces/{id}/smooth` with that level and replace the
drawn outlines with the answer. The slider MUST NOT re-run the trace model, and the outline a
tool is created from MUST be the outline at the level shown.

#### Scenario: Moving the slider redraws the outline at the new level

- **WHEN** the user moves the smoothing slider to 0.8 after a trace
- **THEN** the UI posts level 0.8 to `/smooth` and the drawn ring is the answer's outline at
  the same level

#### Scenario: The slider does not trace again

- **WHEN** the smoothing slider is moved
- **THEN** no `/trace` request is made and the model and candidate count in the status line
  are unchanged

#### Scenario: The slider starts at the level the trace used

- **WHEN** a trace answer carries `level` 0.5
- **THEN** the slider shows 0.5

### Requirement: The trace step can enforce symmetry on the outline

After a trace the Trace step MUST offer an "Enforce symmetry" checkbox (data-testid
`symmetrize`). Toggling it MUST `POST /api/traces/{id}/smooth` with the current level and the
new `symmetrize` value (no model re-run) and replace the drawn outlines with the answer. When
the answer carries a symmetry score the step MUST show it ("Symmetry 94.7 %"). The outline a
tool is created from MUST be the outline drawn at the shown smoothing level and symmetry
setting.

#### Scenario: Turning symmetry on redraws the outline symmetrically

- **WHEN** the user ticks Enforce symmetry after a trace
- **THEN** the UI posts `{level, symmetrize: true}` to `/smooth`, no `/trace` request is
  made, and the drawn ring is the answer's outline

#### Scenario: The score is shown when symmetry is on

- **WHEN** the answer carries `symmetry.score` 0.947
- **THEN** the step shows "Symmetry 94.7 %"

#### Scenario: Turning symmetry off restores the raw outline

- **WHEN** the user unticks Enforce symmetry
- **THEN** the UI posts `symmetrize: false` and the drawn outline is the unsymmetrised one

### Requirement: The trace step offers an outline point editor

The Trace step's result view MUST offer an "Edit outline points" toggle. With it on, every
vertex of the picked candidate's ring MUST be a draggable handle in the corrected photo's
millimetres, sized in CSS pixels whatever the zoom. The editor MUST offer Move, Add point and
Remove point modes, Undo, Reset and Save outline, and MUST refuse removal with a message when
the ring holds `MIN_OUTLINE_POINTS` (3) points.

#### Scenario: The editor shows a handle per vertex

- **WHEN** the user turns the outline editor on with a 56-point candidate picked
- **THEN** 56 handles are drawn at the ring's vertices and the zoom is unchanged

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Move mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

### Requirement: A point is added on the nearest edge

In Add mode a click on or near the ring MUST insert a point on the edge nearest the click,
clamped to the edge, and the ring's order MUST keep the new point between that edge's two
vertices. A click farther than the handle reach MUST change nothing.

#### Scenario: A point is added on the nearest edge

- **WHEN** the user clicks 4 mm from the middle of an edge in Add mode
- **THEN** a point is inserted between that edge's two vertices at the closest point on it

#### Scenario: A click away from the ring adds nothing

- **WHEN** the user clicks the middle of the photo in Add mode
- **THEN** the ring is unchanged

### Requirement: Saving an edit stores the ring without re-tracing

Save outline MUST `POST /api/traces/{id}/outline` with the ring in the candidate's frame, no
model call, and make the picked candidate the saved ring. Unsaved edits MUST NOT survive a
fresh trace, a smoothing change, a symmetry flip or picking another candidate.

#### Scenario: Saving stores the ring without re-tracing

- **WHEN** the user presses Save outline
- **THEN** the UI posts the ring to `/api/traces/{id}/outline`, no `/trace` request is made,
  and the picked candidate shows the saved ring

#### Scenario: Unsaved edits do not survive a new answer

- **WHEN** edits are unsaved and the user changes the smoothing level or toggles symmetry
- **THEN** the drawn ring is the new answer's ring and the edit is cleared

### Requirement: An edited outline becomes the tool

The stored tool MUST cut the edited ring: `POST /api/traces/{id}/to-tool` stores the session's
outline, which the edit replaced.

#### Scenario: The tool carries the edited ring

- **WHEN** a ring is edited, saved and turned into a tool
- **THEN** the tool's outline is the edited ring, point for point

### Requirement: The home page is the tool library

The Home step MUST list the stored tools as cards, each showing the tool's outline drawn from
its points, its name and one meta line (size in millimetres, point count, thickness), MUST
let the user filter the list by name and sort it, and MUST open the bin step for a tool whose
card is chosen. With no tools it MUST say so and point at the uploader.

#### Scenario: A stored tool is shown as a card and opens its bin

- **WHEN** the Home step opens with a stored tool that has an outline
- **THEN** its card draws the outline, its name and the size / point count / thickness line,
  and choosing it opens the bin step

#### Scenario: The filter narrows the cards by name

- **WHEN** the user types part of a tool's name in the filter
- **THEN** only the tools whose name contains it, case-insensitively, are shown, and a query
  that matches nothing says so

### Requirement: A tool can be added by hand from the home page

The Home step MUST offer "Add a tool by hand", opening a form for the name, the thickness and
an optional sample outline. Submitting MUST create the tool through `POST /api/tools`; an
empty name MUST show an error and create nothing.

#### Scenario: A tool is added by hand

- **WHEN** the user opens "Add a tool by hand", types a name and submits
- **THEN** `POST /api/tools` creates it, the card list includes it, and its bin step opens

#### Scenario: A name is required

- **WHEN** the form is submitted with an empty name
- **THEN** an error says a name is required and no tool is created

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (an ink
base, a raised panel, a glass edge, one blue accent) and the components MUST read those
variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #3b9ece` and the bundle contains the Home copy

### Requirement: The home page only uploads the photo

The Home step MUST upload the dropped photo and open the Scale & trace step with the detected
paper corners seeded, and MUST NOT post a scale or a trace request until the user confirms the
scale.

#### Scenario: A photo lands on the scale step, untraced

- **WHEN** a photo of a tool on A4 paper is dropped on the Home uploader
- **THEN** the UI posts only the photo, opens the trace step on the paper corners view with the
  detected corners placed, and no `/sheet` or `/trace` request is made

#### Scenario: Confirming the corners starts the trace

- **WHEN** the user clicks Apply paper scale
- **THEN** the UI posts `/sheet` with the corners and then `/trace`, and shows the traced
  result

### Requirement: A press near a point grabs that point, not the view

In the outline point editor a press within 16 CSS px of a vertex MUST grab that vertex and
MUST NOT pan the photo, whatever the zoom and whether or not the press landed on the drawn dot.
The drag MUST keep the offset at which the vertex was grabbed, and MUST land one undo entry
when the pointer is released.

#### Scenario: A drag pressed 7 px off the dot moves the point, not the photo

- **WHEN** the editor is on and the user presses 7 CSS px to the right of a point's centre and
  drags by (40, 25) CSS px in Move mode
- **THEN** that point's centre ends 7 px left of the cursor and 0 px down (the grab offset) and
  the view transform does not change

#### Scenario: One drag is one undo step

- **WHEN** the user drags a point after any undo
- **THEN** the drag adds one history entry, the redo tail is gone, and one Ctrl+Z returns the
  point to where it was before the drag

### Requirement: The point editor acts on its keys from one shortcut table

While the outline point editor is on, the Trace step MUST bind one keyboard handler driven by
the table in `ui/src/lib/shortcuts.ts`, MUST ignore keys typed into a text field, and MUST act
on the point last pressed or focused, whatever element holds focus.

#### Scenario: A press selects the point the keyboard acts on

- **WHEN** the user presses inside a point's reach and then presses ArrowRight
- **THEN** that point moves 0.5 mm in x

### Requirement: The point editor's shortcuts map to its actions

`V` MUST select Move mode, `A` Add point, `X` Remove point, `Del` and `Backspace` MUST remove
the selected point, the arrows MUST nudge it 0.5 mm (2 mm with Shift), `Ctrl+Z` MUST undo,
`Ctrl+Shift+Z` and `Ctrl+Y` MUST redo, `Esc` MUST close the shortcut list, else clear the
selection, else return to Move mode, and `?` MUST show or hide the list.

#### Scenario: The mode keys switch mode

- **WHEN** the editor is on and the user presses `A`, then `X`, then `V`
- **THEN** the toolbar's Add point, Remove point and Move buttons are active in that order

#### Scenario: The arrow keys and Delete act on the selected point

- **WHEN** the user presses inside a point's reach and presses ArrowRight, Shift+ArrowDown,
  then Delete
- **THEN** that point moves 0.5 mm in x, 2 mm in y, then it is removed
- **AND** a removal that would fall below `MIN_OUTLINE_POINTS` is refused with a message

#### Scenario: Undo and redo step through the point edits

- **WHEN** the user presses Ctrl+Z after two edits, then Ctrl+Shift+Z, then Ctrl+Y
- **THEN** the ring steps back one edit, forward one, back one and forward one, and the Undo
  and Redo buttons disable at the ends of the history

#### Scenario: The question mark shows the shortcut list

- **WHEN** the user presses `?` (Shift and `/` on a keyboard)
- **THEN** the list opens with a row per table entry, and `?` or Esc closes it

#### Scenario: Typing in a field is never a shortcut

- **WHEN** focus is in a text field and the user types `a` or `?`
- **THEN** the mode does not change and the list does not open

### Requirement: Pointer positions are measured from the wrap's content box

The trace step MUST map pointer positions and size its handles from the wrap's content box
(the border excluded), because the stage and its SVG sit inside that border.

#### Scenario: The border is excluded from the mapping

- **WHEN** the wrap is 792 × 1120 CSS px with a 1 px border
- **THEN** the box the mapping uses starts 1 px in from each edge and is 790 × 1118
