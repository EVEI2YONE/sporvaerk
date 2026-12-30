## MODIFIED Requirements

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (a warm
graphite base, a raised panel, a glass edge, one orange accent) and the components MUST read
those variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #ff8a3d` and the bundle contains the Home copy

## ADDED Requirements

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
