## ADDED Requirements

### Requirement: A hovered remove handle highlights what it would remove

Hovering a remove handle on the 2D plane MUST highlight the element the press would take off
the board — the pocket or the channel — in the handle's danger colour (a danger fill tint, a
solid danger outline), along with the handle itself, and MUST clear both when the pointer
leaves.

#### Scenario: Hovering a tool's remove handle lights the pocket

- **WHEN** the pointer is over a placed tool's remove handle
- **THEN** the pocket takes a danger fill tint and a solid danger outline, and the handle fills with the danger colour

#### Scenario: Hovering a channel's remove handle lights that channel

- **WHEN** the pointer is over a channel's remove handle
- **THEN** that channel takes the danger tint and outline and the other channels do not

#### Scenario: Leaving the handle clears the highlight

- **WHEN** the pointer leaves the remove handle
- **THEN** the element and the handle return to their dotted outlines
