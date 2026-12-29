## MODIFIED Requirements

### Requirement: A channel's shape and size are edited in its row

Each channel row MUST offer a remove button, a shape select over the seven cut shapes, the
fields that shape it (a width and height for a stadium, rectangle or rounded square, a radius
readout for a circle, cylinder or square) and a depth in millimetres that may be left empty
to take the bin's cutout depth. A shape, side or depth change MUST post the board and rebuild
the bin.

#### Scenario: A channel's shape changes in the Board group

- **WHEN** the user picks another shape for a channel
- **THEN** the row's fields follow the shape, the posted channel carries the new shape at the
  same centre and the bin is regenerated

#### Scenario: A channel's size is typed in the Board group

- **WHEN** the user changes a channel's width or height
- **THEN** the posted channel carries that side and the bin is regenerated

#### Scenario: A channel is cut to its own depth

- **WHEN** the user types a depth into a channel's depth field
- **THEN** the posted channel carries that `depth_override` and the regenerated bin is cut at
  that depth; an empty field posts no override
