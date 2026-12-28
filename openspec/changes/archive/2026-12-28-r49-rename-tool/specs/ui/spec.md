## ADDED Requirements

### Requirement: A tool is renamed inline from its library card

Clicking a card's name MUST turn it into a focused text field holding the current name with
the text selected, and MUST NOT open the bin; a click anywhere else on the card MUST still
open the bin. Enter MUST commit, Escape MUST cancel, and leaving the field MUST commit.

#### Scenario: Clicking a card's name edits it instead of opening the bin

- **WHEN** the user clicks a card's name
- **THEN** the name becomes a focused text field with the whole name selected and the bin step
  is not opened, while a click on the thumbnail or the meta line opens the bin step

#### Scenario: Enter commits a new name

- **WHEN** the user clicks a card's name, types a new name and presses Enter
- **THEN** the field closes, the card and the API show the trimmed new name, and the bin step
  was never opened

#### Scenario: Escape leaves the name alone

- **WHEN** the user clicks a card's name, changes the text and presses Escape
- **THEN** the field closes and the card shows the old name and nothing was posted

#### Scenario: A blank or unchanged name commits nothing

- **WHEN** the user clicks a card's name, clears the field or leaves it as it was, then presses
  Enter or leaves the field
- **THEN** the field closes, the old name stays and no request names a blank name

#### Scenario: Keys typed in the field do not open the tool

- **WHEN** the name field is open and the user types arrows or presses Enter inside it
- **THEN** the tool is not opened and the bin step is not shown

### Requirement: A renamed tool shows its new name everywhere

A committed rename MUST `POST /api/tools/{id}/name` and MUST show the new name on the card,
in the bin step's tool list and anywhere else the tool is named, without a reload; a failed
rename MUST leave the old name showing and report the error.

#### Scenario: The library and the bin aside follow a rename

- **WHEN** a tool is renamed from its card and then opened
- **THEN** the card and the bin step's tool list both name it by the new name, with no reload
