# sporvaerk

**Status:** rebuilt on branch `rust-foundation` (2026-12-24). The release series R1-R11 is
complete: the Rust backend, the Svelte UI, the tracer, and the bin, foam-sheet and Gridfinity
tray generators all run from this flake (no Python at run time). The legacy Python + TypeScript
pipeline that shipped M1–M63 lives on `main` and in this branch's history.

Storage for a real tool collection in drawers of any dimension: Gridfinity bins (FDM printed)
and shadowfoam cut-outs (scalpel or router). Photos of tools become traced outlines; outlines
become bins, foam cut sheets and CAD parts.

## Where things are

| Path | Holds | Docs |
| --- | --- | --- |
| `backend/` | Rust workspace: `core` (rules), `geom` (bin solids), `store` (SQLite), `api` (axum + binary) | `backend/README.md`, `backend/docs/design.md` |
| `ui/` | Svelte 5 + Vite SPA, built static and served by the backend | `ui/README.md`, `ui/docs/design.md` |
| `nix/` | per-system flake modules | `ARCHITECTURE.md` |
| `openspec/` | changes and live specs | `AGENTS.md` |
| `docs/` | workflow, manual testing, research reports, usage pages | this file |

The domain boundaries are top level: each domain is a directory with its own README and its
own `docs/`. The root holds the flake, the specs and the plans — no source.

## Hard requirements

- Runs on the WSL2 NixOS guest (`workstation`), `x86_64-linux` only. Other systems stay
  commented in `systems` until someone enables and gates one.
- `flake-parts`: outputs are modules under `nix/`, one nixpkgs input, pinned by `flake.lock`.
- No `pip`, `npx`, `uv` or `curl | sh` at run time. Every tool is a nixpkgs package or a flake
  output; every download that feeds a build is a fixed-output derivation.
- `nix flake check` is the gate. Every behaviour change is an OpenSpec change with a delta,
  tests written first, and an evidence row per task.
- The Windows host boundary is deliberate: RealityScan and the SolidCraft GUI run on Windows
  (see `ARCHITECTURE.md`). The flake owns the handoff, not those programs.
- LF line endings (`.gitattributes`, `.editorconfig`).

## Docs

| Document | Covers |
| --- | --- |
| `DECISIONS.md` | Locked choices, findings that resolved questions, open items with defaults |
| `ARCHITECTURE.md` | Components, data flow, the WSL/Windows boundary, target flake layout |
| `MILESTONES.md` | M0–M63 and R1–R11, each with deliverables and the command that proves it |
| `RESEARCH.md` | The research reports in `docs/research/` and what changed the design |
| `docs/workflow.md` | The physical and digital procedure: capture, measure, trace, verify, cut |
| `docs/manual-testing.md` | How to run against a throwaway db, seed real outlines, generate a bin, and what a defect is |
| `docs/research/` | Eight research reports, kept as the evidence base |

## Layout

```
flake.nix                 inputs (nixpkgs, flake-parts, crane, git-hooks, treefmt), one system
backend/                  cargo workspace
  Cargo.toml  Cargo.lock
  crates/core/            sporvaerk-core: pure rules, f64 + serde, no I/O
  crates/geom/            sporvaerk-geom: Gridfinity shell, lip, magnets, pockets → STL
  crates/store/           sporvaerk-store: sqlite, schema, migrations
  crates/trace/           sporvaerk-trace: photo mask -> outline in mm (warp, paper corners, ONNX models)
  crates/api/             sporvaerk-api: axum router + the `sporvaerk` binary
  docs/design.md          boundaries, schema, cache model
ui/                       Svelte 5 + TypeScript + Vite SPA
  src/                    App shell, the trace/bin steps, lib/api.ts and the pure helpers
  docs/design.md          what the UI owns, the SPA fallback, why Svelte
nix/
  rust.nix                crane lib, the fileset, the shared build args
  backend.nix             cargoArtifacts + the package
  ui.nix                  packages.ui (pnpm build) + checks.ui-tests / ui-build
  checks.nix              the gate: openspec, pins, test, clippy, fmt, smoke
  devshell.nix            rustc, cargo, clippy, rustfmt, nextest, openspec, linters
  hooks.nix               pre-commit: formatters, linters, line endings, large files
  treefmt.nix             nixfmt + rustfmt
  openspec.nix            `nix run .#openspec`
.envrc                    `use flake` — nix-direnv caches the shell under .direnv/
openspec/                 changes/ and specs/
docs/                     workflow, manual-testing, research, usage
```

## Non-goals

- A parametric CAD kernel or a general layout web app. The tracer is this tree's own
  (`sporvaerk-trace`, the packaged ONNX models); the bin, foam-sheet and tray generators are
  this tree's own too (`sporvaerk-geom`, `api::foam`, `api::tray`).
- STEP files from our own generator. CadQuery and build123d are not in nixpkgs, and STEP would
  need a network resolver; SolidCraft converts STL to STEP if one is ever needed.
- Driving RealityScan or the SolidCraft GUI from Nix. Both are outside the flake's control
  plane; their interfaces are folders and files.
