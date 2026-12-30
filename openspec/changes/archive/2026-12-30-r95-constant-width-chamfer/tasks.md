# Tasks — r95-constant-width-chamfer

- [x] 1.1 `chamfer::bevel`; `pocket_chamfer` and `cut_chamfer` use it; L-outline test.
- [x] 1.2 Spec delta; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before, on the plier | STL of tool 4 at chamfer 2, 2×4 bin | bevel width per outline vertex min 0.01, max 2.47, mean 1.05 mm; bevel annulus area 380.6 mm2 vs 876 mm2 for a 2 mm bevel round the 438 mm perimeter |
| After, on the plier | same build | bevel width min 1.9, mean 1.99 mm; bevel area 841.2 mm2; at y -40 / 0 the opening is 2.03 / 2.00 mm wider per side (was 1.16 at y -1) |
| geom test | `cargo test -p sporvaerk-geom a_chamfer_is_the_same` | L outline (60 x 10 arm on a 20 x 20 leg) at chamfer 2: top opening 1070..1160 mm2 (the offset gives ~1115; an affine scale gives 1024), floor exactly 800 mm2 |
| geom suite | `cargo test -p sporvaerk-geom` | 55 passed (54 + the new one); 22 s (was 3 s): the stack is 20 unions at chamfer 2 |
| API timing | 3 layout calls, plier, chamfer 2 | 145 ms (was 34 ms) |
| Smoke | `nix flake check --keep-going` | bevel removes 250.3198 mm3 (was 266.6667 — the affine frustum's number); smoke pinned to the new value |
| Validate | `nix run .#openspec -- validate r95-constant-width-chamfer --strict` | valid (prose 375) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r95-constant-width-chamfer --yes` | archived as `2026-12-30-r95-constant-width-chamfer`; geometry ~1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The bevel is conservative: each 0.1 mm slab takes the offset at its bottom, so the bevel is
  never wider than 45 degrees and its floor is the pocket outline exactly (no undercut).
- The chamfer is still not drawn on the 2D plane.

## Follow-up (same change)

| Claim | Command | Result |
| --- | --- | --- |
| Round joins, 40 slabs at chamfer 4 | bin 4 (3x6, two pockets, chamfer 4) | 1.36 s, 104,244 triangles |
| Miter joins | same bin | 0.77 s, 67,966 triangles |
| Miter joins, slabs capped at 24 | same bin | 0.40 s, 49,240 triangles; smoke bevel 253.08 mm3 at chamfer 2 (checks.nix updated) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
