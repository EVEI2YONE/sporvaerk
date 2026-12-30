## REMOVED Requirements

### Requirement: Clearance is a millimetre field with named preset chips

**Reason**: replaced by "A ? tip explains each drawer parameter" — the four chips duplicated
values the Clearance slider already reaches and added four buttons to the drawer; the owner
asked for them to be removed.

**Migration**: none — Clearance is still a millimetre slider beside its typed field, and
Generate bin still posts its value to `/api/bins/layout`.

## MODIFIED Requirements

### Requirement: The drawer's text reads at 12 px or more

Every text in the bin drawer MUST render at 12 px or more — labels, summaries, chips, helper
lines, tooltips and buttons — reading the app.css `--text-xs`, `--text-sm` and `--text-md`
tokens (12, 13 and 14 px); section names MUST be 14 px and body text 13 px. The Cutout
summary MUST use the UI font with tabular numerals.

#### Scenario: Nothing in the drawer is smaller than 12 px

- **WHEN** the drawer is open
- **THEN** the smallest computed font size in it is 12 px, field labels, summaries and tooltips are 12 px, and section names are 14 px

#### Scenario: A parameter label carries its hint

- **WHEN** the user hovers or focuses the `?` beside a parameter
- **THEN** its tooltip names what the parameter does in one or two short sentences, e.g. clearance: `Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.`

## ADDED Requirements

### Requirement: A ? tip explains each drawer parameter

Each parameter in the bin drawer MUST show a `?` button beside its label (`aria-label`
`About <label>`) whose `role="tooltip"` text stays in the DOM and appears on hover or
keyboard focus. The tip MUST be 12 px, at most 15rem wide, and MUST NOT sit inside the
parameter's `<label>`, so pressing it neither focuses a field nor toggles a switch. The
Cutout group MUST show Clearance as a slider with no preset chips.

#### Scenario: The Clearance ? explains clearance

- **WHEN** the user hovers or focuses the `?` beside Clearance
- **THEN** a tooltip appears reading `Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.`

#### Scenario: The tip is readable without hovering

- **WHEN** the drawer is open and nothing is hovered
- **THEN** each tooltip is in the DOM with opacity 0, so a screen reader can read it

#### Scenario: Pressing a ? leaves its switch alone

- **WHEN** the user presses the `?` beside Magnets
- **THEN** the magnets switch stays as it was

#### Scenario: The clearance chips are gone

- **WHEN** the Cutout group is open
- **THEN** the drawer shows no Snug, Standard, Loose or Roomy button
