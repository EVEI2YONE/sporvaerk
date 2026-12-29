## MODIFIED Requirements

### Requirement: A tool's finger holes are edited in the Tool group

The Tool group MUST list the selected tool's finger holes, each row offering a remove button,
a shape select over the seven cut shapes, and the fields that shape it: a radius for a drill,
dish or square, width and height for a stadium, rectangle or rounded square, and a depth in
millimetres that may be left empty to take the pocket depth. It MUST offer **+ Add notch** and
**Clear holes**, and post every change through `POST /api/tools/{id}/finger-holes` before the
bin is regenerated.

#### Scenario: A finger hole is added from the Tool group

- **WHEN** the user presses **+ Add notch** in the Tool group
- **THEN** a 44 × 26 mm stadium is posted through `/api/tools/{id}/finger-holes`, the hole
  appears in the list, and the bin is regenerated so its volume drops by the notch's cut

#### Scenario: A hole is removed from the Tool group

- **WHEN** the user presses the remove button on a hole
- **THEN** the holes left are posted, and with none left the bin is regenerated without it

#### Scenario: A hole's shape changes from the Tool group

- **WHEN** the user picks another shape for a hole
- **THEN** the row's fields follow the shape (radius for circle, cylinder, square; width and
  height for stadium, rectangle, rounded square), the posted cut carries the new shape and the
  bin is regenerated

#### Scenario: A hole is cut to its own depth

- **WHEN** the user types a depth into a hole's depth field
- **THEN** the posted cut carries that `depth_override` and the regenerated bin is cut at
  that depth; an empty field posts no override
