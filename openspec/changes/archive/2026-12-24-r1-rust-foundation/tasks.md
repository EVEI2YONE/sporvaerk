# Tasks — r1-rust-foundation

- [x] 1.1 Branch `rust-foundation`; delete the legacy tree on the branch only.
- [x] 1.2 `backend/crates/core`: `Point`, `ThicknessStation`, `depth_at`,
  `quantise_depth_up`, `station_depth`, `clamp_pocket_depth`, `resolve_pocket_depth` + 5 tests.
- [x] 1.3 `backend/crates/store`: `Store::{open, open_in_memory, migrate, create_tool,
  get_tool, list_tools, replace_stations, delete_tool}`, `StoreError`, `MIGRATIONS` + 6 tests.
- [x] 1.4 `backend/crates/api`: `router`, `/health`, `/api/tools`,
  `/api/tools/{id}`, `/api/tools/{id}/thickness-profile`, `ApiError` + 5 tests.
- [x] 1.5 `nix/rust.nix`, `nix/backend.nix`, `nix/checks.nix`, `nix/devshell.nix`,
  `nix/treefmt.nix` (rustfmt), `nix/hooks.nix`, `flake.nix` (crane input).
- [x] 1.6 `.envrc` with `use flake`; devshell hook writes to stderr only.
- [x] 1.7 `checks.backend-smoke`: the shipped binary over a real SQLite file.
- [x] 1.8 `backend/README.md`, `backend/docs/design.md`, root docs updated.
- [x] 1.9 Gate green (`nix flake check --keep-going`), archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Domain rules | `cargo test -p sporvaerk-core` | 5 passed |
| SQLite store + migrations | `cargo test -p sporvaerk-store` | 6 passed |
| HTTP surface | `cargo test -p sporvaerk-api` | 5 passed |
| The depth rule is load-bearing | `depth_at` mutated to the flat rule, `cargo test` | `a_profile_is_stored_and_its_depths_follow_the_core_rule` FAILED |
| Deps derivation is separate | `nix eval .#packages.x86_64-linux.cargoArtifacts.drvPath` before/after a source edit | unchanged `…-sporvaerk-deps-0.1.0.drv`; rebuild 4.6 s wall |
| A dependency change moves it | add tokio `fs` feature → drv path | changed; reverted → original drv path |
| Dev shell | `nix develop -c rustc --version; cargo nextest --version; openspec --version` | rustc 1.99.0, nextest 0.9.146, openspec 1.14.1 |
| Hook keeps stdout clean | `nix develop -c jq -n '{ok:true}' 2>/dev/null` | valid JSON on stdout |
| nix-direnv caches the shell | `direnv exec . rustc --version` twice | `.direnv/flake-profile-…` + `.rc`; second call 0.15 s wall |
| The package is the working service | `nix build .#checks.x86_64-linux.backend-smoke` | `PASS health, create, thickness profile (depths 34/24 from the core rule), read-back, delete 204, missing 404, sqlite file written` |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` |
