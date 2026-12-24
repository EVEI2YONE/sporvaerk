# Proposal — r1-rust-foundation

## Why

The Python + TypeScript pipeline that shipped M1–M63 is 45 patches on top of an upstream tag
and four hand-written Python packages. Every behaviour is a diff against someone else's tree,
so an upstream release is a merge conflict, and the gate has to rebuild an entire Next.js
application and a Python environment to prove a rule that is three lines of arithmetic.

The owner asked for a rebuild from scratch with stronger foundations: Rust for the backend,
SQLite for storage, one domain per top-level directory, and a flake that builds Rust the way
Nix wants to build it (dependency derivations substituted from a cache, never recomputed).

## What Changes

- The legacy tree leaves branch `rust-foundation`: `patches/`, `src/`, `tests/`, `nix/`
  traces, `examples/`, `scripts/` are deleted there (`main` keeps them).
- **`backend/`** — a cargo workspace of three crates:
  - `sporvaerk-core` — domain types and the pure rules (pocket depth `(t_max + t(u))/2`,
    step quantisation, the 5 mm floor, the max clamp). No I/O, no serde formats, no HTTP.
  - `sporvaerk-store` — SQLite through `rusqlite` (bundled), schema owned by versioned
    migrations under `PRAGMA user_version`.
  - `sporvaerk-api` — `axum` routes over the store, the binary `sporvaerk`.
- **`nix/`** — `rust.nix` (crane `mkLib`, the fileset, the shared args), `backend.nix`
  (`cargoArtifacts` + `buildPackage`), `checks.nix` (openspec, pins, cargo test, clippy,
  fmt, a smoke check that runs the real binary against a real SQLite file), `devshell.nix`,
  `hooks.nix`, `treefmt.nix`, `openspec.nix`.
- **`.envrc`** — `use flake`, so nix-direnv caches the evaluated shell under `.direnv/`.

## Impact

Everything that was verified on `main` stays verified there: this branch replaces the
implementation, not the requirement. `openspec/specs/` keeps the capabilities the pipeline
must still deliver; each is re-specified per domain as the rewrite reaches it. The UI
(`ui/`, Svelte) is the next foundation, not this change.
