## MODIFIED Requirements

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (a warm
graphite base, a raised panel, a glass edge, one orange accent) and the components MUST read
those variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #ff8a3d` and the bundle contains the Home copy

### Requirement: A tool card can be moved to the trash and the trash restored

Pressing a card's trash button MUST `POST /api/tools/{id}/trash`, remove the card from the
library and offer Undo. The library's `Trash` tab MUST list the trashed tools with `Restore`
and `Delete forever` per tool; `Delete forever` MUST ask before it purges, and `Empty trash`
MUST ask once inline.

#### Scenario: Trashing a card can be undone

- **WHEN** the user presses the trash button on a tool card and then Undo
- **THEN** the tool is back in the library with its card

#### Scenario: The trash tab restores a tool

- **WHEN** the user opens the Trash tab and presses Restore on a tool
- **THEN** the trash is empty and the tool is back in the library

#### Scenario: Empty trash confirms before it purges

- **WHEN** the user presses Empty trash and then Delete forever
- **THEN** the trashed tool is gone from the API and its stored bin is pruned with it

#### Scenario: Delete forever removes one tool

- **WHEN** the user presses Delete forever on one trashed tool and accepts the question
- **THEN** that tool is purged and the others stay in the trash

### Requirement: Generate bin stores the ring and opens its bin in one click

While an outline is traced and picked, the inspector MUST offer one primary control, **Generate
bin →**, which flushes any pending edit, stores the traced ring under the typed name (the next
free `tool N` when empty) with the typed thickness (none when empty), builds its bin with the
backend defaults and opens the bin view on the result. With no outline picked the control MUST
NOT be offered.

#### Scenario: The picked outline goes on to the bin in one click

- **WHEN** a trace has answered and the user presses Generate bin
- **THEN** the tool is stored as `tool N`, its bin is requested with the backend defaults, and
  the bin view opens showing the bin the API answered

#### Scenario: A name and thickness are kept

- **WHEN** the user types `spanner` and `12` and presses Generate bin
- **THEN** the stored tool is named `spanner` and is 12 mm thick

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the Generate bin control is not in the document

#### Scenario: A pending edit is stored before the bin is built

- **WHEN** a point was dragged less than 400 ms before the user presses Generate bin
- **THEN** the edited ring is posted before the tool is created, and the tool's outline is the
  edited ring point for point

## ADDED Requirements

### Requirement: The bin follows every setting

A change to any bin setting MUST rebuild the bin once it settles and store it, so that the
downloaded STL is the bin on screen. **Generate bin** stays.

#### Scenario: A setting rebuilds without a button

- **WHEN** the user changes the clearance to 2
- **THEN** the bin is rebuilt and stored with clearance 2 without pressing Generate bin

### Requirement: The drawer takes the finer settings under Advanced

Outer margin and a grid size in cells, top chamfer and padding, and each finger hole's position,
angle and (rounded square) corner radius MUST sit under an Advanced section of their group. A
typed grid holds until Fit grid or a tool is added or removed. A bin name MUST be settable and
kept across saves.

#### Scenario: A typed grid is stored

- **WHEN** the user types 3 into the grid width
- **THEN** the bin is rebuilt 3 cells wide and stored so

### Requirement: Taking the last tool off the board can be undone

Removing the last tool MUST behave as New bin: the stored bin is deleted and Undo restores it.

#### Scenario: Undo after the last tool

- **WHEN** the user removes the only tool and presses Undo
- **THEN** the board and its name are back and stored again

### Requirement: Redrawing an edited outline asks first

With hand edits on the ring, a new scale, a new trace, a smoothing change or a symmetry change
MUST ask before it runs, and MUST leave the ring and the control as they were when declined.

#### Scenario: Declining keeps the edits

- **WHEN** the user drags a point, moves the smoothing slider and declines the question
- **THEN** no `/smooth` request is made and the slider shows the ring's level

### Requirement: The measured length starts empty

The caliper measure's length field MUST start empty, and Apply MUST stay disabled until it
holds a number above 0.

#### Scenario: No scale from a number nobody typed

- **WHEN** the caliper measure is shown for the first time
- **THEN** the length field is empty and Apply caliper scale is disabled

### Requirement: The library lists tools newest first and lists the stored bins

The Tools tab MUST sort newest first by default, with oldest first and name as choices. The
Saved bins tab MUST list each stored bin with its tools and size, open that bin, and delete it
after asking.

#### Scenario: A stored bin reopens

- **WHEN** the user presses a bin in the Saved bins tab
- **THEN** the bin view shows that bin's board and no second bin is stored

### Requirement: Selected tools start a bin, a tray or a foam sheet

Each tool card MUST carry a checkbox. With tools checked the library MUST offer a new bin, tray
or foam sheet of exactly those tools.

#### Scenario: Two tools make one bin

- **WHEN** the user checks two tools and presses New bin
- **THEN** the bin view holds both side by side and the bin is stored

### Requirement: The app offers a light theme

Every view's header MUST carry one theme toggle. The app MUST start dark, and MUST keep the
user's choice across reloads.

#### Scenario: The choice survives a reload

- **WHEN** the user switches to the light theme and reloads the page
- **THEN** the light palette is applied

### Requirement: A phone gets the view stops as a bottom bar

At 800 px wide or less the header's view stops MUST sit in a bar fixed to the bottom of the
screen, and the page MUST NOT scroll sideways.

#### Scenario: The stops move down

- **WHEN** the bin view is open at 447 px wide
- **THEN** Home, Trace, Bin, Foam and Tray are in a bar at the bottom edge
