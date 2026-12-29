## ADDED Requirements

### Requirement: A tool's finger holes are edited in the Tool group

The Tool group MUST list the selected tool's finger holes, each row offering a remove button
and the fields that shape it: a radius for a drill, dish or square, width and height for a
stadium or rectangle. It MUST offer **+ Add notch** and **Clear holes**, and post every change
through `POST /api/tools/{id}/finger-holes` before the bin is regenerated.

#### Scenario: A finger hole is added from the Tool group

- **WHEN** the user presses **+ Add notch** in the Tool group
- **THEN** a 44 × 26 mm stadium is posted through `/api/tools/{id}/finger-holes`, the hole
  appears in the list, and the bin is regenerated so its volume drops by the notch's cut

#### Scenario: A hole is removed from the Tool group

- **WHEN** the user presses the remove button on a hole
- **THEN** the holes left are posted, and with none left the bin is regenerated without it
