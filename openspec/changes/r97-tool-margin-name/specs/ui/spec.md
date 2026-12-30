## REMOVED Requirements

### Requirement: Padding is a millimetre slider in the Cutout group

**Reason**: renamed — the parameter bounds every tool the way the outer margin bounds the
bin, so it is now the tool margin; the slider, the hint and the summary say so.

**Migration**: none; the API and store field is still `padding`.

## ADDED Requirements

### Requirement: The tool margin is a millimetre slider in the Cutout group

The Cutout group MUST offer a **Tool margin** slider beside its typed field (0–10 mm, step
0.5, `data-testid` `tool-margin-slider`) bound to `padding` on `/api/bins/layout`,
`/api/tools/{id}/bin` and the stored bin. The Cutout summary MUST read `tool margin N mm`
when N is above zero and keep its three-part form at zero.

#### Scenario: The tool margin slider reaches the request

- **WHEN** the user drags the Tool margin slider to 2 and presses Generate bin
- **THEN** the Tool margin field reads 2, the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer · tool margin 2 mm`, and the request body carries `"padding":2`

#### Scenario: A zero tool margin leaves the summary as it was

- **WHEN** the user presses Generate bin with the tool margin at 0
- **THEN** the Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer` and the request body carries `"padding":0`
