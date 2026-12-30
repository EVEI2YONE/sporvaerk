## MODIFIED Requirements

### Requirement: A bin answer reports the inset its cut kept

Every bin answer (`POST /api/bins/layout`, `/api/bins/nest` and `POST /api/tools/{id}/bin`) MUST
carry `x-sporvaerk-inset-mm`: the inset the pockets were clipped to, in millimetres, as
`interior_inset` computed it — the wall/lip rule (`2.6` with the stacking lip, `1.6` without)
or the request's `margin_mm` when that is larger. The number MUST be the one the answer's own
cut used, never a constant.

#### Scenario: A bin with the stacking lip reports the lip's reach

- **WHEN** a bin is built with the stacking lip on (the default) and `margin_mm: 0`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `2.6000`

#### Scenario: A bin without the stacking lip reports the wall thickness

- **WHEN** the same bin is built with `stacking_lip: false` and `margin_mm: 0`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `1.6000`

#### Scenario: Both bin routes report the same inset

- **WHEN** a single-tool bin and a placed layout are built with the same lip and margin
- **THEN** both answers carry the same `x-sporvaerk-inset-mm`

#### Scenario: A bin with no margin named reports the default 5 mm

- **WHEN** a bin is built without `margin_mm`
- **THEN** the answer carries `x-sporvaerk-inset-mm` `5.0000`, with or without the lip

## ADDED Requirements

### Requirement: A bin's outer margin is the keep-out every cut respects

`BinSpec.margin_mm` MUST raise the interior inset to
`max(bin_interior_inset(wall_thickness, stacking_lip), margin_mm)`, and the pocket clip, the
channel clip, the finger-hole clip and every chamfer MUST use that inset, so nothing is cut
closer to the bin's edge than the margin. `BinSpec`'s own default is 0 (the wall/lip rule
alone); the bin routes default to `DEFAULT_MARGIN_MM`.

#### Scenario: A pocket past the margin is clipped

- **WHEN** a pocket that spans a 2 × 1 bin is cut with `margin_mm: 5` and with `margin_mm: 0`
- **THEN** both bins are watertight and the 5 mm bin has the larger volume (less cut at the wall)

#### Scenario: A margin below the wall rule keeps the rule

- **WHEN** the interior inset is asked for a 1.6 mm wall, the lip on and a margin of 1 mm
- **THEN** the inset is 2.6 mm
