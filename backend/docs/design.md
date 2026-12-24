# Backend design

## Boundaries

```
            ┌──────────────────────────────────────────┐
            │ sporvaerk-api  (axum, HTTP, errors)      │
            └───────────────┬─────────────┬────────────┘
                            │             │
              rules         │             │  rows
                            ▼             ▼
            ┌────────────────────┐   ┌────────────────────┐
            │ sporvaerk-core     │   │ sporvaerk-store    │
            │ f64 + serde only   │   │ sqlite + migrations│
            └────────────────────┘   └────────────────────┘
```

`core` does not know a database exists. `store` does not know a depth exists. `api` is the
only crate that knows both, and it holds no rule of its own: a number in a response comes
from calling `core`.

## One implementation per rule

| Rule | Function | Test |
| --- | --- | --- |
| pocket depth | `core::depth_at` | `the_depth_rule_is_half_the_max_plus_the_station` |
| depth step | `core::quantise_depth_up` | `depths_round_up_to_the_step` |
| floor + clamp | `core::clamp_pocket_depth` | `the_pocket_floor_is_five_millimetres_and_the_bin_maximum_clamps` |
| precedence | `core::resolve_pocket_depth` | `an_override_wins_over_the_measured_thickness_and_the_bin_default` |

## Errors

One type per layer. `StoreError::{Sqlite, NotFound}` maps to `ApiError::{NotFound, Conflict,
Internal}` in a single `From` impl, so a status code is decided in one place. A missing row
is a 404 with `{"error": "..."}`, never a 500.

## SQLite

A single connection behind a `Mutex`, not a pool: queries are short and synchronous, and a
pool inside an async handler buys contention. `foreign_keys` is enabled on open and the
stations table cascades, so deleting a tool cannot orphan stations.

Migrations are a `&[&str]` slice; each entry runs in its own transaction and bumps
`user_version`. There is no down migration: a released version is moved forward, and a
pre-release database is discardable.

## Nix wiring

`nix/rust.nix` builds the crane library from the flake's own nixpkgs pin (`mkLib pkgs`) and
the fileset; `nix/backend.nix` makes `cargoArtifacts` and the package; `nix/checks.nix`
derives tests, clippy, fmt and the smoke run from the same args + artefacts.

| Attribute | What it is |
| --- | --- |
| `packages.cargoArtifacts` | dependencies, built from a dummy source; changes only with the lockfile |
| `packages.backend` (default) | the workspace built on those artefacts; `doCheck = false` |
| `checks.backend-tests` | `cargo test` on the artefacts |
| `checks.backend-clippy` | `--all-targets -- --deny warnings` |
| `checks.backend-fmt` | `cargo fmt --check` |
| `checks.backend-smoke` | the packaged binary over a real SQLite file |
| `checks.pins` | rustc and openspec versions vs recorded literals |
| `checks.openspec`, `checks.pre-commit`, `checks.treefmt` | repo hygiene |
