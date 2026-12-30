# Tasks — r96-tool-margin

- [x] 1.1 geom `margin.rs`; api layout shifts + 409 + margin ring; ui band + drag stop.
- [x] 1.2 Spec deltas + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom: two pockets 10 mm apart at padding 5 | `cargo test -p sporvaerk-geom margin` | gap after the shift is 5.00 mm (10 tests in the module) |
| geom: two pockets 5 mm apart | same | every shift zero |
| geom: footprint through the wall keep-out | same | pocket top pulled to 7.5 (5 + 2.5) |
| geom: three pockets | same | every pair's gap >= 5 mm; a 74 x 74 interior cannot hold them and returns None (first test run chose that interior by mistake) |
| api: two tools touching | `cargo test -p sporvaerk-api two_tools_closer` | second centre reported at y 48 (was 43), first stays 21 |
| api: tool at the wall | `the_margin_holds` | centre 28.75 (5.25 + 2.5 + 21) |
| api: cannot fit | `a_margin_that_cannot` | 409 |
| ui | `pnpm test`; `pnpm check` | 325 passed (ringsOverlap: apart false, crossing true, inside true, touching true, 5 mm gap false and -5 true; pointInRing; translateRing); 0/0 |
| Live API | two tools 110 mm apart in a 2 x 9 bin, padding 5 | second centre moved to y 298.018 (gap 5 from the first pocket's bottom); rings answer carries margin rings (138 and 78 points) |
| Live board | browser, bin 4 (padding 5) | `margin-5` (138 pts) and `margin-4` (78 pts) drawn dashed rgba(59,158,206,0.28); a drag of the plier toward the Wera leaves it at x 70..112, y 10..152 (stopped at the band) |
| Validate | `nix run .#openspec -- validate r96-tool-margin --strict` | valid (geometry 432, backend 367, ui 283 chars) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r96-tool-margin --yes` | archived as `2026-12-30-r96-tool-margin` |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The margin is the existing `padding` bin parameter (the legacy rib): its label in the drawer
  is still **Padding**.
- A layout that cannot keep the margin answers 409; a stored bin whose tools no longer fit
  does too until they are moved.
- Channels keep their own wall keep-out (`inset + clearance + padding`); a channel's band
  against a tool is not enforced yet.
