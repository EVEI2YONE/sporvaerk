# Tasks — r92-plane-draws-cut-ring

- [x] 1.1 geom `pocket_rings`; api `?rings=1`; ui `layoutRings`, `ringAt`, plane draws the ring.
- [x] 1.2 Spec deltas + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The bug, measured | API tool 5 outline + STL of bin 4 (2x6, clearance 5) | outline neck 7.10 mm; STL pocket floor at the neck 17.1 mm wide |
| geom rings | `cargo test -p sporvaerk-geom` | 54 passed: a 7 mm outline at clearance 5 reports a 17 mm ring and the bin loses 17 x 30 x 20 mm3; a 40 x 60 outline in a 2 x 1 bin at margin 5 reports a 31.5 mm ring with its top at 5.25 |
| api rings | `cargo test -p sporvaerk-api the_rings_answer` | 200: `pockets[0].outer` 50 x 30 for a 40 x 20 outline at clearance 5, centred on the placement, `grid` 2x1, `interior` 4 numbers; first run 400 (axum's serde bool rejects `rings=1`) -> `Option<String>` + `wants_rings()` |
| ui | `pnpm test`; `pnpm check`; `pnpm build` | 315 passed (ringAt: unmoved -> same array, drag -> shifted centre with the same 50 x 30, 90 deg -> 30 x 50 about the same centre); 0 errors 0 warnings; built |
| Live rings answer | `curl -X POST /api/bins/layout?rings=1` (bin 4 body) | 2500 bytes: grid 2x6, interior 5.25:5.25:78.75:246.75, one ring of 132 points, channel echoed |
| Live ring vs STL | ring at y 50/120/150 vs STL floor width | 21.65 vs 21.57, 39.43 vs 39.73, 42.65 vs 42.79; neck floor at y 94.4: 17.1 |
| Live drawing | browser, Wera bin | `pocket-5` path 132 points, area 6965.96 mm2 (answer 6965.89), neck 17.13 mm at y 70-80 (was 7.10) |
| Backend restart | release build + `systemctl --user restart sporvaerk-backend.service` | `/health` `{"status":"ok","tools":3}` |
| Validate | `nix run .#openspec -- validate r92-plane-draws-cut-ring --strict` | valid (geometry prose 366, ui prose 398) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r92-plane-draws-cut-ring --yes` | archived as `2026-12-30-r92-plane-draws-cut-ring`; geometry +1, ui ~1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The plane draws the pocket at its cut size; the 2 mm top chamfer's rim flare is not drawn.
- Finger holes keep `cutFootprint` (cut at their own size, no clearance growth).
