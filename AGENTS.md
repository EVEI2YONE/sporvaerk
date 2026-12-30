# AGENTS.md

How to work in this repository. `README.md` maps the docs; `DECISIONS.md` records choices and
the alternatives rejected. This is the part needed *before* editing.

## Verify

```bash
nix flake check --keep-going   # the gate: every check, and the printed count
nix fmt                        # formatting (nixfmt + rustfmt)
nix develop                    # rustc 1.99.0, cargo, clippy, rustfmt, cargo-nextest,
                               # openspec, statix, deadnix (or: direnv allow, once)
cargo test --locked            # the backend suite (234 tests)
cd ui && pnpm test             # the UI unit tests (259 tests)
```

**The devshell or a flake app is the only environment for local work.** `nix develop -c <cmd>`
for tests and one-off commands, `nix run .#<app>` for the tools this flake ships,
`nix shell .#<package> -c <cmd>` for nothing else. `.envrc` carries `use flake`, so with
nix-direnv the shell is cached under `.direnv/` and entering the directory is free. Nothing is installed
into a profile and no `pip`/`npx`/`uv` runs outside `flake.lock`. Every version resolves from
the one nixpkgs pin, and `checks.pins` fails the gate when `nix flake update` moves one of them
without the literal in `nix/checks.nix` being edited in the same commit.

`nix flake check` prints "running N flake checks"; read `N`, not just the verdict. A run that
reports 0 executed proves nothing about a changed tree. `statix`, `deadnix` and `treefmt` are
pre-commit hooks, not part of `nix fmt`'s verdict — the hooks run on commit and again as
`checks.pre-commit`.

**The dev server is the user unit `sporvaerk-backend.service`** (`~/.config/systemd/user/`,
enabled at boot): it runs `backend/target/release/sporvaerk` on 8787 with `SPORVAERK_MODELS`
and `ORT_DYLIB_PATH` set in the unit. After a `cargo build --release` restart it with
`systemctl --user restart sporvaerk-backend.service`. Never kill its process and start a bare
binary: a cargo build carries neither variable (the packaged `nix build .#default` binary bakes
both in) and `POST /api/traces/{id}/trace` answers 503 `no models directory: set
SPORVAERK_MODELS to the directory of .onnx files`.

## Layout

| Path | Holds |
| --- | --- |
| `flake.nix` | inputs, `systems`, the `perSystem` block |
| `backend/` | Rust workspace: `core` rules, `store` SQLite, `api` axum + binary |
| `ui/` | Svelte 5 + Vite SPA: `src/`, `docs/design.md` |
| `nix/` | per-system modules: `perSystem.*` outputs, one file per output family |
| `openspec/` | changes (`changes/<name>/`) and live specs (`specs/<capability>/`) |
| `tests/` | fixtures and check scripts that need a tree copy |
| `docs/` | workflow, research reports, usage pages |
| `*.md` at root | plan: README, DECISIONS, ARCHITECTURE, MILESTONES, RESEARCH |

A per-system file in `nix/` is imported inside `perSystem`, so it sets `packages`, `apps`,
`checks`, `treefmt`, `pre-commit` directly — not `perSystem.*`. `./.` is lexical only in
`flake.nix`; elsewhere take `root` from `_module.args` (a path that crosses an `import` turns
into a store path, which `fileset.toSource` refuses).

## Core modules (sporvaerk's rules)

One implementation per rule, each with its own unit test. The backend is a cargo workspace of
five crates; a rule belongs in `sporvaerk-core`, persistence in `sporvaerk-store`, HTTP in
`sporvaerk-api`, bin solids in `sporvaerk-geom`, and the photo-to-outline pipeline in
`sporvaerk-trace`. Extend these instead of adding a second copy.

| Rule | Where |
| --- | --- |
| pocket depth `(t_max + t(u)) / 2` | `backend/crates/core/src/lib.rs` `depth_at` |
| depth step up-quantisation | `core::quantise_depth_up` |
| 5 mm floor + bin max clamp | `core::clamp_pocket_depth` |
| override -> thickness -> cutout precedence | `core::resolve_pocket_depth` |
| tools + thickness stations storage, migrations | `backend/crates/store/src/lib.rs` `Store`, `MIGRATIONS` |
| tool and profile routes, error -> status mapping | `backend/crates/api/src/lib.rs` `router`, `ApiError` |
| the process, flags, bound-address line | `backend/crates/api/src/main.rs` |
| Gridfinity constants, base units, lip, magnets | `backend/crates/geom/src/shell.rs` |
| pocket section (winding normalised after the y-mirror), depth-banded cutters | `backend/crates/geom/src/pocket.rs` |
| binary STL writer, watertight edge check | `backend/crates/geom/src/stl.rs` |
| depth bands (pure) | `backend/crates/core/src/lib.rs` `depth_bands`, `merge_bands`, `cap_bands` |
| outline smoothing (the legacy pipeline) | `backend/crates/geom/src/smooth.rs` |
| multi-tool nesting | `backend/crates/geom/src/nest.rs` |
| cut vocabulary (Cut, CutShape, PlanOutline, tolerance tessellation) | `backend/crates/core/src/cut.rs` |
| finger holes + channels (one outline primitive, one extrusion, no overshoot) | `backend/crates/geom/src/cuts.rs` |
| top-edge chamfers (pocket + cut frustums) | `backend/crates/geom/src/chamfer.rs` |
| finger channels (bin-level scoops, interior clip, keep-out clamp) | `backend/crates/geom/src/lib.rs`, `backend/crates/core/src/lib.rs` |
| placement rules (auto-size, centring, fractions) | `backend/crates/core/src/lib.rs` |
| the tool→bin bridge | `backend/crates/geom/src/bridge.rs` |
| the foam cut sheet (shelf packing, DXF, SVG check strip) | `backend/crates/api/src/foam.rs` |
| the Gridfinity tray (bin sizing, pocket SVGs, manifests) | `backend/crates/api/src/tray.rs` |
| tray→foam sheet from a tray directory | `backend/crates/api/src/tray2foam.rs` |
| `POST /api/bins/generate` | `backend/crates/api/src/lib.rs` `generate_bin` |
| outline attach (`POST /api/tools/{id}/outline`) | `backend/crates/api/src/lib.rs` `set_outline`, `store::set_outline` |
| outline parsing + bin info (UI) | `ui/src/lib/outline.ts` |
| the bin view (drawer, 2D plane, 3D viewer) | `ui/src/components/BinStep.svelte`, `LayoutPlane.svelte`, `BinViewer.svelte`; `ui/src/lib/drawer.ts`, `viewer.ts` |
| serving the UI: SPA fallback, JSON 404 for `/api/*`, traversal refusal | `backend/crates/api/src/lib.rs` `router_with_ui`, `serve_ui` |
| the only API client; stations parsing | `ui/src/lib/api.ts`, `ui/src/lib/stations.ts` |
| the Foam and Tray views | `ui/src/components/FoamStep.svelte`, `TrayStep.svelte` |

The legacy Python/TypeScript rule table (photo handles, scale, rotation, wall clamps) is the
requirement record on `main` and in `openspec/specs/`; a capability is re-specified and
re-tested in Rust as the rewrite reaches it.

## Conventions

- **No package manager at run time.** No `pip install`, `npx`, `npm install -g`, `uv` or
  `curl | sh`. A tool is a nixpkgs package or a flake output; a downloaded input is a
  fixed-output derivation with a hash.
- **Everything is tracked before Nix sees it.** `nix build`, `nix run` and `nix flake check`
  read the git-tracked tree; `git add` first or you test the previous revision.
- **LF only.** `.gitattributes` and `.editorconfig` enforce it; the hook repairs it on commit.
- **Commit text is short.** Subject <= 72 chars, imperative, no period; a body is at most
  What / Why / Proof.
- **The WSL/Windows boundary is deliberate.** Tracefinity, the generators and `solidcraft-cli`
  run in the WSL2 NixOS guest; RealityScan and the SolidCraft GUI run on Windows and exchange
  files through a folder. See `ARCHITECTURE.md`.
- **No dead code.** A commented-out block says why it is kept, or it is deleted.

## Specs (OpenSpec)

A behavior change starts in `openspec/changes/<name>/` (proposal, spec delta, tasks), not in
code. `openspec list --specs` before proposing; `openspec validate <name> --strict` before
applying and before archive; `openspec archive <name> --yes` when the work lands.
Procedure: the `openspec` skill. Pure refactors and dependency bumps set `skip_specs: true`.

The CLI comes from the flake — `nix run .#openspec -- <command>` — so the version is the one
in `flake.lock` and nothing is installed into a profile.

**Spec first, test second, both before the code.** A change states what the system must do as
requirements with scenarios; each scenario becomes a check whose name states it; each task
names the command that proves it. A requirement without a check is a wish, and a task without
an evidence command is unproven.

**Done means archived.** A change with every task ticked is finished; archive it in the same
commit as the last task. A decision is a row in the change's `design.md` (option taken,
rejected, falsifier); a verdict is a row in `tasks.md` `## Evidence` (claim, command, result).
