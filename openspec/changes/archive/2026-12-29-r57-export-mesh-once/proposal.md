# r57-export-mesh-once — export the mesh once, not twice, per bin response

## Why

Every bin response computes the headers `bin.stl()` (which extracts the mesh with
`get_mesh_gl64(-1)` and writes the binary STL) and `bin.is_watertight()` (which extracts the
mesh again and walks every edge). Measured on this host, a 3×5×4 bin: `is_watertight()`
1.24 ms + `stl()` 0.41 ms = 1.65 ms, of which the second extraction is pure waste — the same
mesh was already in hand. Behaviour does not change: the same STL bytes and the same
`x-sporvaerk-watertight` header, produced from one extraction.

## What Changes

- `backend/crates/geom/src/stl.rs` — a `binary_stl_with_watertight(m) -> Result<(Vec<u8>, bool), StlError>`
  that extracts the mesh once, checks watertightness on it and writes the STL from it;
  `binary_stl` delegates to it.
- `backend/crates/geom/src/lib.rs` — `Bin::stl()` and `Bin::is_watertight()` stay (they are
  the public API), and a `Bin::export()` returns `(stl_bytes, watertight)` from one
  extraction. The four STL routes in the API call `bin.export()` once.
- `backend/crates/api/src/lib.rs` — the four routes (`generate_bin`, `layout_bin`,
  `nest_bin`, the tool bin route) take both from `export()`.

No spec delta: the observable contract (STL bytes, headers) is unchanged; `skip_specs: true`.

## Out of scope

- No change to the watertightness rule or the STL format; no caching across requests.
