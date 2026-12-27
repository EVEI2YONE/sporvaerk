## ADDED Requirements

### Requirement: A bin answer reports the inset its cut kept

Every bin answer (`POST /api/bins/layout` and `POST /api/tools/{id}/bin`) MUST carry
`x-sporvaerk-inset-mm`: the wall/lip inset the pockets were clipped to, in millimetres, as
`bin_interior_inset` computed it for that request — `2.6000` with the stacking lip, `1.6000`
without. The number MUST be the one the answer's own cut used, never a constant.

#### Scenario: A bin with the stacking lip reports the lip's reach

- **WHEN** a bin is built with the stacking lip on (the default)
- **THEN** the answer carries `x-sporvaerk-inset-mm` `2.6000`

#### Scenario: A bin without the stacking lip reports the wall thickness

- **WHEN** the same bin is built with `stacking_lip: false`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `1.6000`

#### Scenario: Both bin routes report the same inset

- **WHEN** a single-tool bin and a placed layout are built with the same lip setting
- **THEN** both answers carry the same `x-sporvaerk-inset-mm`
