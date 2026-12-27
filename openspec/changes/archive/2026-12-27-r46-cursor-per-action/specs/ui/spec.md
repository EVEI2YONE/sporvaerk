## ADDED Requirements

### Requirement: The cursor names the action under the pointer

While the editor is on in Edit mode the wrap MUST show the grabbing hand over a vertex, the add
cursor (`copy`) over an edge midpoint dot or the ring, the plain arrow away from the ring, and
the closed hand (`grabbing`) while a drag runs. In Remove mode it MUST show `pointer` over a
vertex and the plain arrow elsewhere. The cursor MUST come from the same hit test a press uses,
and `pointerleave` MUST clear it.

#### Scenario: The cursor follows the target under the pointer

- **WHEN** the pointer moves over a vertex, a midpoint dot, the ring and open space
- **THEN** the cursor reads `grab`, `copy`, `copy`, `default` in turn

#### Scenario: The cursor closes while dragging

- **WHEN** the user drags a vertex and releases it
- **THEN** the cursor is `grabbing` during the drag and `default` once off the ring

#### Scenario: Remove mode points at a vertex

- **WHEN** Remove mode is armed and the pointer is over a vertex, then over the ring
- **THEN** the cursor is `pointer`, then `default`

#### Scenario: Leaving the canvas clears the cursor

- **WHEN** the pointer leaves the canvas while over a vertex
- **THEN** the cursor is `default`
