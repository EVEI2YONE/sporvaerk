## ADDED Requirements

### Requirement: Padding is a millimetre slider in the Cutout group

The Cutout group MUST offer a Padding slider beside its typed field (0–10 mm, step 0.5,
`data-testid` `padding-slider`) bound to `padding` on `/api/bins/layout`,
`/api/tools/{id}/bin` and the stored bin. The Cutout summary MUST read `padding N mm` when N
is above zero and keep its three-part form at zero.

#### Scenario: The padding slider reaches the request

- **WHEN** the user drags the Padding slider to 2 and presses Generate bin
- **THEN** the Padding field reads 2, the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer · padding 2 mm`, and the request body carries `"padding":2`

#### Scenario: Padding 0 leaves the summary as it was

- **WHEN** the user presses Generate bin with padding 0
- **THEN** the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer` and the request body carries `"padding":0`
