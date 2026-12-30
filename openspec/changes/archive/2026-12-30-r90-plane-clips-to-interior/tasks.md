# Tasks — r90-plane-clips-to-interior

- [x] 1.1 geom/api: `interior_layout_rect`, the header, the clamp to it.
- [x] 1.2 ui: `parseInterior`, `clipToInterior`, `polygonArea`, `cutFootprint`, the plane draws clipped.
- [x] 1.3 specs + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (api, old expectation) | `cargo test -p sporvaerk-api a_placement_outside_the_margin` | left `1:26.2500:21.0000:0`, right `1:26.0000:21.0000:0` (the clamp now uses the exact interior) |
| Red (ui) | `pnpm test` | 2 failed on first run: stadium area 448.37 vs 449.10 and circle area 78.04 vs 78.54 — the 8-segment arcs were too coarse; raised to 16 (64-point circle) |
| geom | `cargo test -p sporvaerk-geom` | 52 passed: `interior_layout_rect` 2x1 = 1.85/1.85/82.15/40.15, margin 5 = 5.25/5.25/78.75/36.75; a 76x30 pocket at margin 5 removes 73.5 * 30 * 20 mm3 (within 1 mm3); a pocket inside the interior is cut whole |
| api | `cargo test -p sporvaerk-api` | 105 passed: `x-sporvaerk-interior-mm` = `5.2500:5.2500:78.7500:36.7500` on layout and single-tool; placement at x 2 answers 26.2500 (5.25 + 21), margin 0 answers 22.8500; a pocket inside the reported interior loses 42 x 22 x 20 mm3 |
| ui | `pnpm test`; `pnpm check`; `pnpm build` | 310 passed (clipToInterior: inside untouched, 76x30 fixture 2205 mm2, right/bottom crossing, wholly outside -> [], larger than interior -> interior area, concave L keeps its notch at 234 mm2, 60-point star stays inside; cutFootprint: square 4 points 100 mm2, stadium corner 6 and 449.1 mm2, rounded square 4 / clamped 10, circle at radius, rotation swaps the box, clipped stadium loses only the part past 5.25); svelte-check 0/0; built |
| Live keep-out | browser, Wera bin (2x5, margin 5) | rect x 5.25, y 5.25, 73.5 x 199.5 = the API's `5.2500:5.2500:78.7500:204.7500` |
| Live clip | browser | drawn pocket 134 points, 0 points outside the keep-out, min y 5.25, max y 204.75 (touching both clip edges), area 4591.67 mm2 |
| Channel | add a 40x12 stadium via the pill, then remove it | drawn as a `<path>` of 66 points, 448.87 mm2 (stadium 449.10); removed again -> `no channels` |
| Validate | `nix run .#openspec -- validate r90-plane-clips-to-interior --strict` | valid |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r90-plane-clips-to-interior --yes` | archived as `2026-12-30-r90-plane-clips-to-interior`; geometry +1, ui +1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Measured discrepancy still open

The plane draws the tool outline; the geometry cuts outline + fit clearance (1 mm). Wera bin:
drawn 4591.67 mm2 vs cut 5017.13 mm2 (volume 475525.1431 - 375182.4906 mm3 over 20 mm depth).
The difference is the 1 mm halo (about 425 mm2 = perimeter x clearance). Closing it means the
plane draws the grown ring: the API sends the ring it cut, or the UI offsets the outline by the
clearance (a rule that lives in the backend today).
