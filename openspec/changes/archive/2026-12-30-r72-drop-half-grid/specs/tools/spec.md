## REMOVED Requirements

### Requirement: A bin is auto-sized from its tool

**Reason**: replaced by "A bin is auto-sized from its tool in whole cells" — the half-grid
sizing this requirement described (a 0.5-unit snap and a fractional grid) is removed; the
auto-size rule now snaps to whole cells only.

**Migration**: none for a caller — `auto_size` no longer takes the flag, and a fractional
`grid_x`/`grid_y` is refused with 409.

## ADDED Requirements

### Requirement: A bin is auto-sized from its tool in whole cells

`sporvaerk-core` MUST size a grid from an outline's bounding box in whole cells only: `need =
span + 2·inset + 2·pre + 0.5 mm`, cells `max(1, ceil(need / 42))`, never above 25 units per
axis or 100 cells. A fractional `grid_x` or `grid_y` MUST be refused with 409. The interior
inset MUST be the wall thickness, or the stacking lip's 2.6 mm reach when the bin has a lip.

#### Scenario: Whole-cell sizing

- **WHEN** `auto_size` is given 42×22 mm with a 1.6 mm inset, and again 35×20
- **THEN** the grids are 2×1 and 1×1; an 11×10 grid does not fit and 25.5×1 is refused
