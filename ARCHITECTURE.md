# Architecture

One pipeline, two machines. Everything that needs Linux, Nix or a loopback service lives in
the WSL2 NixOS guest; the two programs that cannot be packaged there run on Windows and
exchange files with the guest.

> **Scope of the current releases (D32, D39):** RealityScan and the scan handoff are out of scope.
The diagram below is the whole target architecture; the Rust release branch implements the
tracer, the bin generator, the foam cut sheet, the Gridfinity tray and the tray->foam sheet
itself (`sporvaerk-trace`, `sporvaerk-geom`, `api::foam`, `api::tray`, `api::tray2foam`). The
legacy Python/TypeScript tools (`outline2foam`, `outline2tray`, `tray2foam`, `layout`,
`solidcraft-cli`, `outline2bin`) and the local LLM remain on `main` as the requirement record.

```mermaid
graph LR
  subgraph Windows["Windows 11 host (RX 9070 XT)"]
    Phone["Phone camera on a fixed mount"]
    RS["RealityScan 2.2<br/>photogrammetry (AMD GPU)"]
    SCGUI["SolidCraft desktop GUI<br/>(optional, CAD)"]
    Slicer["Slicer"]
  end

  subgraph WSL["WSL2 NixOS guest (sporvaerk flake)"]
    TF["Tracefinity 0.12.0<br/>nginx :3000 / uvicorn :8000 / Next :3001<br/>CPU ONNX: isnet, birefnet-lite"]
    O2F["outline2foam (M2)<br/>shapely + ezdxf"]
    O2B["outline2bin (M3, optional)<br/>openscad-unstable"]
    PLAN["drawer layout planner (M4)"]
    SCD["solidcraft-cli (M5)<br/>headless CAD + MCP stdio"]
    LLM["local LLM (M6)<br/>llama.cpp / ollama (Vulkan or ROCm)"]
  end

  Shared["~/tools-data (shared folder)"]
  Phone -->|"photo on calibration paper"| Shared
  Shared --> TF
  TF -->|"outlines JSON/SVG, bins STL/3MF"| Shared
  Shared --> O2F
  Shared --> O2B
  O2F -->|"1:1 SVG/DXF"| Shared
  O2B -->|"STL/3MF"| Shared
  Phone -->|"photo sets of complex objects"| RS
  RS -->|"OBJ/GLB/STL mesh + scale"| Shared
  Shared --> SCGUI
  Shared --> SCD
  LLM -.->|"OpenAI-compatible :11434"| TF
  LLM -.->|"assistant endpoint"| SCGUI
  LLM -.->|"HTTP"| SCD
  Shared --> Slicer
  TF --> PLAN
  PLAN --> O2F
```

## Components

| Component | Where | What it does | Interface | Milestone |
| --- | --- | --- | --- | --- |
| Tracefinity (`tracefinity/tracefinity` 0.12.0, MIT) | WSL | Photo → traced outline → tool library → Gridfinity bin STL/3MF + SVG | HTTP web UI on a loopback port; JSON files under its storage dir | M1 |
| Foam cut sheet (`api::foam`, ours) | WSL | Stored tool outlines + drawer W×H + foam thickness + clearance → one 1:1 cut sheet (printable SVG with a 22 mm check strip and two rulers, millimetre DXF with panel/pocket/label layers) and a manifest | `POST /api/foam/sheet`, `/api/foam/sheet.dxf`, `/api/foam/sheet.svg`; the Foam view | r70 |
| Gridfinity tray (`api::tray`, ours) | WSL | Stored tool outlines → the smallest Gridfinity bin that holds them (solid interior, stacking lip, pockets cut to the tool depth), a watertight STL, one pocket SVG per tool and a manifest | `POST /api/tray/manifest`, `/api/tray/stl`, `/api/tray/pocket/{i}`; the Tray view | r71 |
| Tray→foam sheet (`api::tray2foam`, ours) | WSL | A tray manifest + its pocket SVGs → a 1:1 shadow-foam cut sheet (panel = the bin outer footprint, pockets at the tray positions, cut depth/base recorded) | `POST /api/tray2foam/sheet`, `/sheet.dxf`, `/sheet.svg` | r71 |
| RealityScan 2.2 (Epic, free < $1M revenue) | Windows | Photo set → triangle mesh, scaled by a typed distance | `RealityScan.exe -headless` / `.rscmd`; files | M7 |
| Local LLM (llama.cpp / ollama) | TBD in M6 | Tool naming for Tracefinity (`TOOL_LABEL_PROVIDER=ollama`); assistant for SolidCraft | OpenAI-compatible HTTP on loopback | M6 |

## Data contracts

| Artifact | Producer | Consumer | Shape |
| --- | --- | --- | --- |
| Photo | phone | Tracefinity, RealityScan | JPEG/HEIC; top-down, A4/Letter calibration paper in frame |
| Tool outline | the tracer (`sporvaerk-trace`) | the store, the bin generator, the foam/tray generators | Closed polygon in mm (`Vec<Point>`), stored on the tool row |
| Bin | `sporvaerk-geom` (`build_bin`) | slicer | Binary STL, Gridfinity 42 mm grid, watertight |
| Foam cut sheet | `api::foam` | scalpel / router / laser | DXF (R2010) + SVG at 1:1 mm; layers: `panel`, `pocket`, `label`; 22 mm check strip on the SVG |
| Drawer layout | planner | slicer, `outline2foam` | JSON: drawer W×H×depth, grid origin, bin placements, tool→pocket assignments |
| Mesh from scan | RealityScan | SolidCraft, `outline2bin` | OBJ/GLB/STL; not watertight by default; scaled by typed distance or scale bar |
| Design | SolidCraft | slicer, STEP consumers | `.sc` plus STL/3MF/STEP exports |
| Tray | `api::tray` (r71) | slicer | `bin.stl`, `pocket-<i>.svg`, `manifest.json` (bin cells/units/outer, params, pockets); no STEP or `.sc` here |
| Foam sheet from a tray | `api::tray2foam` (r71) | scalpel / router / laser | `sheet.dxf`, `sheet.svg`, `manifest.json` (panel = bin outer footprint, pockets at tray positions, `cut.tool_depth_mm`/`cut.base_mm`) |


## Hard limits inherited from the platform

- **GPU compute in the guest is not available out of the box.** WSL2 has no `/dev/kfd`; ROCm
  reaches the GPU through `librocdxg`, which neither nixpkgs nor NixOS-WSL ships; Vulkan in
  WSL on RDNA4 currently fails at D3D12 device creation. Tracing is CPU (the vendor's
  supported path); a local LLM must be served either from Windows or after a `librocdxg`
  spike.
- **Tracefinity is single-process state.** One uvicorn worker, in-memory JSON stores, no
  database; edits to the storage dir while the service runs are overwritten. Stop before
  restoring.
- **Tracefinity downloads model weights at runtime unless pre-seeded.** `u2netp.onnx` loads
  at backend import, so a missing file is a boot failure offline.
- **No STEP from our code** (no CadQuery/build123d in nixpkgs); the tray generator writes
  STL only (no `.step`, no `.sc`). A STEP export would be its own change.
- **RealityScan is out of scope** for these releases (D32) and the SolidCraft plugin path is
  not used: the tray is built by `sporvaerk-geom` itself.

## Non-goals

A parametric CAD kernel, a general layout web UI, a slicing UI (existing slicers), photo
processing beyond what the tracer does. The bin, foam-sheet and tray generators are this tree's
own (no OpenSCAD, no SolidCraft).

## Rust backend (r1)

```
backend/crates/
  core/    pure rules: depth_at, quantise_depth_up, clamp_pocket_depth, depth_bands, cap_bands
  geom/    Gridfinity shell, lip, magnets, pockets (flat and depth-banded), finger holes
           and bin-level channels (7 shapes), top-edge chamfers, binary STL, outline
           smoothing (Chaikin + Douglas-Peucker), multi-tool nesting
  store/   sqlite: Store, StoreError, MIGRATIONS (PRAGMA user_version)
  api/     axum: router(state), router_with_ui(state, dir), ApiError, the `sporvaerk` binary,
           plus the foam sheet (foam.rs), the Gridfinity tray (tray.rs) and tray->foam (tray2foam.rs)
ui/        Svelte 5 + Vite SPA: builds to dist/, served by the binary with --ui-dir
```

Dependencies point inward only: `api` -> `core` + `store`; `store` -> nothing but sqlite;
`core` -> serde + thiserror. The build splits in two derivations (`cargoArtifacts` from the
lockfile, then the workspace), so a source edit never recomputes a dependency.

## Flake outputs

One nixpkgs input pinned by `flake.lock`, plus `flake-parts`, `crane` and `git-hooks`. The
legacy Python pipeline's outputs (`tracefinity`, `outline2foam`, `outline2tray`, `tray2foam`,
`solidcraft-cli`, `gridfinity-plugin`) live on `main`.

| Output | What |
| --- | --- |
| `packages.backend` (default) | the cargo workspace built with crane over `cargoArtifacts` |
| `packages.cargoArtifacts` | the dependencies alone, hashed from `Cargo.toml` + `Cargo.lock` |
| `packages.openspec`, `apps.openspec` | the spec CLI from the pin |
| `apps.sporvaerk` | the backend binary |
| `devShells.default` | rustc 1.99.0, cargo, clippy, rustfmt, cargo-nextest, openspec, linters |
| `checks.openspec` | `openspec validate --all --strict` over the tracked tree |
| `checks.pins` | rustc and openspec versions vs the recorded literals |
| `checks.backend-tests` | `cargo test --locked` on the artefacts |
| `checks.backend-clippy` | `cargo clippy --all-targets -- --deny warnings` |
| `checks.backend-fmt` | `cargo fmt --all -- --check` |
| `packages.ui` | the static UI build (Svelte 5 + Vite, pnpm from the pin) |
| `packages.ui-pnpm-deps` | the pnpm dependency tree (`fetchPnpmDeps`, pinned by the lockfile) |
| `checks.ui-tests` | vitest over `ui/src/lib` |
| `checks.ui-build` | the built bundle carries the app shell and the API URLs |
| `checks.backend-smoke` | the packaged binary over a real SQLite file, API only then with `--ui-dir`: health, create, profile, read-back, delete, 404; UI served with SPA fallback; `POST /api/bins/generate` returns a watertight binary STL (77806.2671 mm³, the exact prism); a stored tool becomes a 2×1 bin (76437.6416 mm³); two stored tools nest into a 3×1 bin at rotation 0 each; a stored finger hole cuts a 563.04 mm³ scoop; a 2 mm chamfer bevels the pocket; a finger channel cuts the bin and clips to the interior |
| `checks.pre-commit`, `checks.treefmt` | formatters and hooks |
