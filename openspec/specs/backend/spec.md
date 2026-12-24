# backend Specification

## Purpose
The Rust backend of sporvaerk: a three-crate cargo workspace (pure rules, SQLite
persistence, HTTP surface plus the `sporvaerk` binary) built with crane as split dependency
artefacts, with a gate that runs the shipped binary and a dev shell cached by nix-direnv.

## Requirements

### Requirement: The backend is a Rust workspace

The backend MUST be a cargo workspace under `backend/` with three crates: `sporvaerk-core`
for domain types and pure rules, `sporvaerk-store` for persistence, `sporvaerk-api` for the
HTTP surface and the `sporvaerk` binary. `sporvaerk-core` MUST NOT depend on a database, a
web framework or the filesystem.

#### Scenario: The binary builds from the workspace

- **WHEN** `nix build .#backend` runs
- **THEN** the build produces `bin/sporvaerk` and its build inputs contain no system sqlite

#### Scenario: The core crate is pure

- **WHEN** `backend/crates/core/Cargo.toml` is read
- **THEN** its only dependencies are `serde` and `thiserror`

### Requirement: The pocket depth rule has one implementation

`sporvaerk-core` MUST implement `depth_at(t, t_max) = (t_max + min(t, t_max)) / 2`,
`quantise_depth_up(value, step)`, the 5 mm floor with the bin maximum clamp, and the
override -> thickness -> cutout-depth precedence. Every other crate MUST call these.

#### Scenario: Handle thick, bit holder thin

- **WHEN** the rule is asked for the depth of a 33 mm handle and a 13 mm bit holder
- **THEN** the depths are 33.0 mm and 23.0 mm, and at step 2.0 mm they are 34.0 and 24.0

#### Scenario: A flat rule fails the tests

- **WHEN** `depth_at` is replaced by a constant `t_max`
- **THEN** `cargo test` fails

### Requirement: Storage is SQLite with versioned migrations

`sporvaerk-store` MUST persist tools and their thickness stations in SQLite, with the schema
owned by an ordered migration list tracked in `PRAGMA user_version`. Opening a store twice
MUST apply nothing the second time, a missing tool MUST be a typed `NotFound` error, and
deleting a tool MUST delete its stations.

#### Scenario: A tool round trips

- **WHEN** a tool is created with a name and thickness and read back from a reopened file
- **THEN** the name, thickness and version are the ones written

#### Scenario: Stations are replaced, not appended

- **WHEN** a tool's stations are replaced twice
- **THEN** only the second set is stored, in order

#### Scenario: A missing tool is not a sqlite error

- **WHEN** a tool id that does not exist is read
- **THEN** the result is `StoreError::NotFound(id)`

### Requirement: The HTTP surface is a testable router

`sporvaerk-api` MUST expose `/health`, `GET|POST /api/tools`, `GET|DELETE /api/tools/{id}`
and `POST /api/tools/{id}/thickness-profile`, with one error type mapped to HTTP statuses.
The router MUST be constructible as a value so tests drive it without binding a socket.

#### Scenario: A tool's whole lifecycle over HTTP

- **WHEN** a tool is created, listed, read and deleted against the in-memory router
- **THEN** the statuses are 201, 200 with one entry, 200 with the tool, 204, and then 404

#### Scenario: The profile response carries the depths

- **WHEN** a profile of a 33 mm and a 13 mm station is posted with step 2.0
- **THEN** the response reports `t_max` 33.0 and depths `[34.0, 24.0]`

#### Scenario: An empty name is refused

- **WHEN** a tool is created with a blank name
- **THEN** the status is 409 and the body names the field

### Requirement: The flake builds Rust with split dependency artefacts

The flake MUST build the workspace with crane as two derivations: `cargoArtifacts`
(`buildDepsOnly`, from a fileset of `Cargo.toml`, `Cargo.lock` and `crates/`) and the
package built on top of it. An edit to our crates MUST leave the `cargoArtifacts`
derivation path unchanged; a dependency change MUST change it.

#### Scenario: A source edit does not rebuild dependencies

- **WHEN** a line is edited in `backend/crates/core/src/lib.rs`
- **THEN** `cargoArtifacts.drvPath` is the same store path as before the edit

#### Scenario: A dependency edit does move the artefacts

- **WHEN** a feature is added to a workspace dependency in `backend/Cargo.toml`
- **THEN** `cargoArtifacts.drvPath` is a different store path

### Requirement: The gate proves the shipped binary, not just the build

`checks.backend-smoke` MUST run the packaged `sporvaerk` binary over a real SQLite file:
answer `/health`, create a tool, post a thickness profile, read the depths back, read the
tool back, delete it and see 404 afterwards.

#### Scenario: The smoke check passes on the packaged binary

- **WHEN** `nix build .#checks.x86_64-linux.backend-smoke` runs
- **THEN** it prints a PASS line naming health, create, profile, read-back, delete and 404

### Requirement: The dev shell is cached by nix-direnv

The flake MUST expose a default dev shell carrying rustc, cargo, clippy, rustfmt,
cargo-nextest and openspec from its own pin, with `.envrc` containing `use flake`, and the
shell hook MUST write its banner to stderr only. Because nix-direnv evals the hook in the
shell that entered the directory, the hook MUST be shell-agnostic: one line, one store path,
optionally followed by `|| true`, with no command substitution, braced group, list, pipe or
redirection.

#### Scenario: Entering the directory reuses the cached shell

- **WHEN** `direnv exec . rustc --version` runs after the shell has been cached
- **THEN** a `.direnv/flake-profile-*` exists and the call returns without re-evaluating

#### Scenario: The hook does not corrupt stdout

- **WHEN** `nix develop -c jq -n '{ok:true}' 2>/dev/null` runs
- **THEN** stdout is valid JSON

#### Scenario: Fish sources the hook without a syntax error

- **WHEN** `direnv export fish` is sourced by fish
- **THEN** fish prints the banner to stderr, reports no syntax error, and the exported
  environment still provides `cargo` and `CARGO_TARGET_DIR`

#### Scenario: A bash-only hook fails the gate

- **WHEN** `shellHook` is a braced group or command substitution instead of one command word
- **THEN** `checks.devshell-hook` fails and names the offending hook text

### Requirement: A pin check fails on toolchain drift

`checks.pins` MUST record the resolved `rustc` and `openspec` versions and fail when they
differ from the recorded literals, and MUST prove the comparer can fail.

#### Scenario: The pin check reports and self-tests

- **WHEN** `nix build .#checks.x86_64-linux.pins` runs
- **THEN** its output has one `tool version` line per pinned tool and the build succeeds
