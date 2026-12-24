# Tasks — r10-finger-channels

- [x] 1.1 Legacy oracle: a 2×1×4 bin (magnets off, lip off, cutout depth 20; shell
  93826.250598) with a bin-level channel: cylinder r5 at centre 92256.085027; cylinder r5 at
  x = 2 (clipped) 93011.178864; stadium 24×10 89473.336336; rectangle 12×8 91905.770606;
  r5 with a 0.8 bevel 92245.640536; ball dish r6 92927.286859.
- [x] 1.2 `spec.rs`: `BinSpec.channels`.
- [x] 1.3 `chamfer.rs`: `clip_to_interior` (interior prism intersection).
- [x] 1.4 `build_bin`: cut the channels, clip them, and bevel + clip their top edge.
- [x] 1.5 6 channel tests: no pockets, shapes parity, wall clip, bevel, alongside a pocket,
  manifold validity.
- [x] 1.6 `core`: `channel_half_extents`, `channel_centre_bounds`, `clamp_channel_centre`
  + 2 tests.
- [x] 1.7 API: channels through the generate body (1 test) and the nest request (clamped).
- [x] 1.8 `backend-smoke`: a centre channel cuts 92256.085027 mm³, a wall channel stays
  watertight.
- [x] 1.9 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy channel oracle | legacy `ManifoldSTLGenerator.generate_bin` with `channels=[...]`, no polygons | 92256.085027 / 93011.178864 / 89473.336336 / 91905.770606 / 92245.640536 / 92927.286859 mm³ |
| Channel parity | `cargo test -p sporvaerk-geom channel_tests` | 6 passed; each volume equal to the legacy to 1e-3 |
| Wall clip | `a_channel_never_breaches_the_wall` | a drill at x = 2 cuts to 93011.178864, the clipped volume |
| Bevel | `a_channel_is_bevelled_and_clipped_too` | 92245.640536 at 0.8 mm |
| Keep-out clamp | `cargo test -p sporvaerk-core` | 17 passed (footprint (12,5), 90° swap, 45° square, clamped centre, oversized centred) |
| API | `cargo test -p sporvaerk-api` | 16 passed (a centre channel 92256.085027; a wall channel > centre and clipped) |
| Workspace | `cargo test --workspace --locked` | 91 passed (16 api + 17 core + 46 geom + 12 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`; the channel cuts 92256.085027, wall channel watertight |
