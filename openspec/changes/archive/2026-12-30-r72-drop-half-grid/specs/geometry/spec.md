## ADDED Requirements

### Requirement: A grid is a whole number of cells

`sporvaerk-core` MUST accept only a grid of whole cells: `grid_fits` is false when `grid_x` or
`grid_y` is below 1 or is not an integer. Every bin route (`/api/bins/generate`,
`/api/bins/layout`, `/api/bins/nest`, `/api/tools/{id}/bin`, stored bins) MUST refuse a
fractional `grid_x`/`grid_y` with 409 naming whole cells. The deck builder MUST build whole
equal cells only.

#### Scenario: A fractional grid is refused

- **WHEN** `grid_fits(2.5, 1.0)` is asked, or a bin is posted with `grid_x: 2.5`
- **THEN** `grid_fits` is false and the answer is 409 naming whole cells

#### Scenario: A whole-cell grid is still accepted

- **WHEN** a stored 40 × 20 tool is auto-sized or a 2×2 bin is posted
- **THEN** the grid is whole cells and the bin is built
