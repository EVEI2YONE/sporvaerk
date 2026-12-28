## MODIFIED Requirements

### Requirement: The home page is the tool library

The Home step MUST list the stored tools as cards, each showing the outline, its name and one
meta line (size, point count, thickness), MUST let the user filter by name and sort, MUST open
the bin step for a card chosen, and MUST give each card a trash button top-right (muted at
rest, `--danger` on hover or focus) that moves the tool to the trash without opening the bin.
With no tools it MUST say so and point at the uploader.

#### Scenario: A stored tool is shown as a card and opens its bin

- **WHEN** the Home step opens with a stored tool that has an outline
- **THEN** its card draws the outline, its name and the size / point count / thickness line,
  and choosing it opens the bin step

#### Scenario: The filter narrows the cards by name

- **WHEN** the user types part of a tool's name in the filter
- **THEN** only the tools whose name contains it, case-insensitively, are shown, and a query
  that matches nothing says so

#### Scenario: A card's trash button does not open the bin

- **WHEN** the user presses the trash button on a card
- **THEN** the tool moves to the trash and the bin step is not opened

## ADDED Requirements

### Requirement: A tool card can be moved to the trash and the trash restored

Pressing a card's trash button MUST `POST /api/tools/{id}/trash` and remove the card from the
library, and the tools section MUST then offer `Trash (n)`. Opening the trash MUST list the
trashed tools with `Restore` and `Delete forever` per tool, and `Empty trash` MUST ask once
inline before purging. `← Library` MUST return to the library grid.

#### Scenario: Trashing a card moves it out of the library

- **WHEN** the user presses the trash button on a tool card
- **THEN** the card leaves the grid, the count drops by one and `Trash (1)` appears

#### Scenario: The trash panel restores a tool

- **WHEN** the user opens the trash and presses Restore on a tool
- **THEN** the trash is empty and the tool is back in the library with its card

#### Scenario: Empty trash confirms before it purges

- **WHEN** the user presses Empty trash and then Delete forever
- **THEN** the trashed tool is gone from the API and its stored bin is pruned with it

#### Scenario: Delete forever removes one tool

- **WHEN** the user presses Delete forever on one trashed tool
- **THEN** that tool is purged and the others stay in the trash
