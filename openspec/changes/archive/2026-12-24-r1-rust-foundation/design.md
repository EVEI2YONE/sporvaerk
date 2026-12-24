# Design — r1-rust-foundation

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Rust, one cargo workspace, three crates (`core` / `store` / `api`) | one crate with modules; Elixir/Phoenix | a rule that needs to move out of `core` to get a test means the boundary is wrong |
| 2 | SQLite via `rusqlite` with `bundled` sqlite3 | `sqlx` (async, needs a runtime for migrations), a JSON file | `cargo test` links without a system sqlite: proven by the build having no sqlite in `buildInputs` |
| 3 | Schema versioned in `PRAGMA user_version` with an ordered migration list | a `.sql` directory + a migration CLI; `sqlx` migrations | opening a store twice applies nothing the second time — `a_new_store_is_migrated_to_the_current_version` |
| 4 | `crane` with `buildDepsOnly` + `buildPackage`, toolchain from the flake's own nixpkgs | `naersk`, `fenix`, `buildRustPackage` | an edit to `crates/core/src/lib.rs` leaves the `cargoArtifacts` drv path unchanged; a dependency edit changes it |
| 5 | `axum`, router as a value, tests drive it with `tower::ServiceExt::oneshot` | binding a port in tests; actix | the route tests pass with no socket and no port |
| 6 | Dev shell through `pkgs.mkShell` + `.envrc` (`use flake`) | `craneLib.devShell` | `direnv exec . rustc --version` works with the shell cached under `.direnv/` |
| 7 | Error handling: one `StoreError`, one `ApiError` mapped to statuses in `From` | `anyhow` in the library crates | a missing tool is a 404 with a JSON body, not a 500 |
| 8 | `nix flake check` stays the gate; `pins` records `rustc` and `openspec` | leaving the pin check behind with the Python tree | a `nix flake update` that moves the toolchain fails `checks.pins` |

## Boundaries

`core` is pure: f64 arithmetic and serde derives. `store` owns SQL and nothing else: it does
not compute a depth. `api` owns HTTP, error mapping and wiring; it computes a response by
calling `core`. A rule that ends up in `api` belongs in `core`.

## Cache model

`cargoArtifacts` is `buildDepsOnly` over a `fileset` of `Cargo.toml`, `Cargo.lock` and
`crates/`: it is built from a dummy source, so its hash changes only when a dependency
changes. `buildPackage` reuses it, so a source edit recompiles our three crates and nothing
else. Measured: `cargoArtifacts` drv `…-sporvaerk-deps-0.1.0.drv` unchanged across a source
edit (rebuild 4.6 s wall), changed by adding a tokio feature.

## Legacy specs

`openspec/specs/` (tracefinity, outline2foam, …) describe behaviour that this branch no
longer implements. They are kept as the requirement record to re-specify per domain rather
than deleted with the code; a spec is renegotiated when the rewrite reaches its capability.
