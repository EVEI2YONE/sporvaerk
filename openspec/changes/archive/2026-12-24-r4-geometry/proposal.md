# Proposal — r4-geometry

## Why

The rebuild has rules (`sporvaerk-core`) and an HTTP surface (`sporvaerk-api`) but no way to
turn a tool outline into a printable bin. The legacy pipeline generated bins with
`manifold3d` (C++ bindings) in Python; the rebuild needs the same solid — the Gridfinity
shell, its stacking lip, magnet holes, flat pockets and the depth-banded pockets of M63 —
with the volumes the legacy generator produced for the same specs.

## What Changes

- **`sporvaerk-core`**: `Band { u0, u1, depth_mm }`, `depth_bands`, `merge_bands`,
  `cap_bands`, `DEPTH_BAND_STEP_MM` 0.1, `MIN_STATION_THICKNESS_MM` 0.1 — the depth-profile
  bands as pure rules (no I/O, no dependency), 4 new tests.
- **`sporvaerk-geom`** (new crate, pure Rust `manifold-rust` 0.19 — no C++, no cmake, no
  network): `shell.rs` (Gridfinity constants, rounded rectangle, base units, wall body,
  stacking lip + notch, magnet holes), `pocket.rs` (interior inset/rect, pocket section with
  winding normalisation, profile bands, banded and flat cutters), `stl.rs` (binary STL
  writer, watertight edge check), `spec.rs` (`BinSpec`, `Pocket`, `DepthProfile`,
  `ProfileStation`), `lib.rs` (`build_bin`, `Bin`, `layout_to_solid`).
- **`sporvaerk-api`**: `POST /api/bins/generate` takes a `BinSpec` + pockets and returns a
  binary STL (`model/stl`) with headers `x-sporvaerk-volume-mm3`,
  `x-sporvaerk-triangles`, `x-sporvaerk-watertight`; a non-positive grid is a 409. Two api
  tests (10 api tests total, 28 workspace tests).
- **`nix/checks.nix`**: `backend-smoke` builds a bin through the packaged binary and asserts
  the legacy volume (77826.2938 mm³), watertightness, the STL's binary size and its header.

## Impact

The geometry pipeline is Rust-only. The legacy Python generator's numbers are the oracle:
every volume is asserted against the value it produced for the same spec — except
  pocket cuts, where the legacy `CrossSection` has a float32 area bias (923.99784 for an
exact 924 mm² rectangle): there the exact prism is the oracle.
