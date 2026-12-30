## ADDED Requirements

### Requirement: The bin view fits one screen

The bin view MUST fit the viewport: at 1920 × 1080 the page MUST NOT scroll, the drawer and
both panes MUST end inside the viewport, and the panes MUST take the height the drawer
leaves. The 2D plane MUST scale the bin to fit its pane (letterboxed, never sized by the
bin's own aspect), and the drawer MUST keep scrolling inside itself.

#### Scenario: A 2x4 bin opens without a page scroll

- **WHEN** the bin view opens at 1920 x 1080 on a 2x4 bin
- **THEN** the document is no taller than the viewport, the 2D plane and the 3D view end above the fold, and the whole bin is drawn inside the plane

#### Scenario: A tall bin does not stretch the pane

- **WHEN** the bin is taller than its pane is wide
- **THEN** the 2D plane's SVG is the height of its pane, not the bin's aspect height, and the bin is drawn scaled to fit
