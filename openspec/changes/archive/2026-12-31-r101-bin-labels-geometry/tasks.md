# Tasks — r101-bin-labels-geometry

- [x] 1.1 text.rs + Label in spec + build_bin wiring + tests.
- [x] 1.2 Spec; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| rings and area | `cargo test -p sporvaerk-geom text` | 3 passed: "AB" at 1.4 mm covers 1.2128 mm² for sans and serif; engraved and raised both move the volume by area times depth |
| backend | `cargo test` | api 111, core 47, geom 64, store 31, all pass |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r101-bin-labels-geometry --yes` | archived as `2026-12-30-r101-bin-labels-geometry` |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The layout frame sits 0.25 mm outside the solid; a label anchored at y = 1.05 sits on the
  1.6 mm wall band. Labels bigger than the band overhang the tray unless placed on a bin with
  pockets/cavity — the API and UI must clamp them into material.
- Licence text for the bundled fonts is still to be added.
