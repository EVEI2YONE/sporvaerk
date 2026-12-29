# backend/

The Rust backend: a cargo workspace of five crates. Domain docs live here, beside the code.

| Crate | Path | Owns |
| --- | --- | --- |
| `sporvaerk-core` | `crates/core` | domain types and the pure rules (pocket depth, step, clamps) |
| `sporvaerk-geom` | `crates/geom` | Gridfinity bin solids: shell, lip, magnets, pockets, binary STL |
| `sporvaerk-store` | `crates/store` | SQLite, the schema and its migrations |
| `sporvaerk-trace` | `crates/trace` | photo mask to outline in millimetres: warp, paper corners, mask smoothing, the ONNX models |
| `sporvaerk-api` | `crates/api` | the HTTP surface, the `sporvaerk` binary, and the foam-sheet / Gridfinity-tray / tray-to-foam generators (`src/foam.rs`, `tray.rs`, `tray2foam.rs`) |

See `docs/design.md` for the boundaries, the schema and the cache model.

## Run

```bash
nix develop              # or: direnv allow, once
cargo test --locked      # 234 tests across the five crates
cargo clippy --all-targets
cargo fmt --all
cargo run -- --port 8787 --db sporvaerk.db
curl http://127.0.0.1:8787/health
curl -sS -D - -o bin.stl -X POST http://127.0.0.1:8787/api/bins/generate \
  -H 'content-type: application/json' \
  -d '{"grid_x":2,"grid_y":1,"height_units":4,"magnets":false,"stacking_lip":false}'
# a bin for one stored tool (auto-sized, clearance-grown, smoothed by default)
curl -sS -D - -o tool.stl -X POST http://127.0.0.1:8787/api/tools/1/bin
# several stored tools nested into one bin
curl -sS -D - -o nest.stl -X POST http://127.0.0.1:8787/api/bins/nest \
  -H 'content-type: application/json' -d '{"tool_ids":[1,2]}'
```

The binary takes `--port` (`0` asks the kernel for a free port and prints the bound one),
`--db` (a file path; `SPORVAERK_PORT` / `SPORVAERK_DB` are the environment spelling).

## Schema

`tools(id, name, thickness_mm)` and `thickness_stations(tool_id, ordinal, u, thickness_mm)`.
Migrations are an ordered list in `crates/store/src/lib.rs`; `PRAGMA user_version` records
how many are applied. Adding one appends to the list — never edit an applied entry.
