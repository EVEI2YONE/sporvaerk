## ADDED Requirements

### Requirement: The plane's focus mark is its own dotted outline

Clicking or focusing a pocket, a channel or a handle on the 2D plane MUST NOT show the
browser's default focus ring. Keyboard focus MUST show through the element's own outline: the
focused pocket or channel at its full-strength dotted stroke, a focused handle with a 2.5 px
ring.

#### Scenario: A clicked element shows no browser box

- **WHEN** the user clicks a placed tool or a channel
- **THEN** no focus box is drawn around it, and its outline stays the dotted hairline

#### Scenario: Keyboard focus reads through the outline

- **WHEN** the pocket or a channel has keyboard focus
- **THEN** its dotted outline takes the full colour (accent for a pocket, amber for a channel) and no browser box is drawn

#### Scenario: A focused handle brightens its ring

- **WHEN** a turn, reset or remove handle has keyboard focus
- **THEN** its ring stroke is 2.5 px and no browser box is drawn
