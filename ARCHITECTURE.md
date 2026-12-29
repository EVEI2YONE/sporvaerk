# Architecture

One pipeline, two machines. Everything that needs Linux, Nix or a loopback service lives in
the WSL2 NixOS guest; the two programs that cannot be packaged there run on Windows and
exchange files with the guest.

> **Scope of the current releases (D32):** RealityScan and the scan handoff are out of scope;
the diagram below shows the whole target architecture, including components that are not in
the Rust release branch (`outline2foam`, `outline2tray`, `tray2foam`, `layout`, `solidcraft-cli`,
`outline2bin` closed unbuilt, the local LLM) and the legacy tool it leaves behind.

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
| `outline2foam` (ours) | WSL | Outline SVGs + drawer W×H + foam thickness + clearance → one 1:1 cut sheet (SVG, DXF) with a panel layer and pocket layers | `nix run .#outline2foam -- …` | M2 |
| `outline2bin` (ours, conditional) | WSL | Outline → Gridfinity bin pocket via OpenSCAD (`wromijn/openscad-gridfinity-block` or `kennetek/gridfinity-rebuilt-openscad` as inputs) | `nix run .#outline2bin -- …` | M3 |
| Drawer layout planner (ours) | WSL | Drawer dimensions + chosen tools → gridfinity grid placement + foam panel assignment; JSON record | `nix run .#layout -- …` | M4 |
| SolidCraft CLI (upstream flake, `v0.68.0`) | WSL | Headless parametric CAD; MCP server over stdio or loopback HTTP; STEP/STL/3MF/DXF export | `solidcraft-cli mcp`, `run`, `export` | M5 |
| `outline2tray` (ours) | WSL | Tracefinity outline SVGs → SolidCraft Gridfinity bin (pinned Gridfinity plugin 1.7.6, solid, stacking lip) with the outlines buffered and cut into the top face | `nix run .#outline2tray -- --out DIR --tool-depth MM OUTLINE.svg…` | M8 |
| `tray2foam` (ours) | WSL | Rebuild an `outline2tray` bin as a 1:1 shadow-foam cut sheet: panel = the bin's outer footprint, pockets at the tray's positions, depth/base recorded | `nix run .#tray2foam -- --tray DIR --out DIR [--foam 30]` | M9 |
| RealityScan 2.2 (Epic, free < $1M revenue) | Windows | Photo set → triangle mesh, scaled by a typed distance | `RealityScan.exe -headless` / `.rscmd`; files | M7 |
| Local LLM (llama.cpp / ollama) | TBD in M6 | Tool naming for Tracefinity (`TOOL_LABEL_PROVIDER=ollama`); assistant for SolidCraft | OpenAI-compatible HTTP on loopback | M6 |

## Data contracts

| Artifact | Producer | Consumer | Shape |
| --- | --- | --- | --- |
| Photo | phone | Tracefinity, RealityScan | JPEG/HEIC; top-down, A4/Letter calibration paper in frame |
| Tracefinity outline | Tracefinity | `outline2foam`, `outline2bin` | Closed polygon in mm, per-tool SVG (`SVG export`) and the JSON tool library under the storage namespace |
| Bin | Tracefinity / `outline2bin` | slicer | STL or 3MF, Gridfinity 42 mm grid |
| Foam cut sheet | `outline2foam` | scalpel / router / laser | DXF (R12/2010) + SVG at 1:1 mm; layers: `panel`, `pocket`, `label` |
| Drawer layout | planner | slicer, `outline2foam` | JSON: drawer W×H×depth, grid origin, bin placements, tool→pocket assignments |
| Mesh from scan | RealityScan | SolidCraft, `outline2bin` | OBJ/GLB/STL; not watertight by default; scaled by typed distance or scale bar |
| Design | SolidCraft | slicer, STEP consumers | `.sc` plus STL/3MF/STEP exports |
| Tray | `outline2tray` (M8) | slicer, SolidCraft | `bin.stl`, `bin.step`, `bin.sc`, `script.json`, `manifest.json` (bin cells/units, plugin id+approval, pockets) |
| Foam sheet from a tray | `tray2foam` (M9) | scalpel / router / laser | `sheet.dxf`, `sheet.svg`, `manifest.json` (panel = bin outer footprint, pockets at tray positions, `cut.tool_depth_mm`/`cut.base_mm`) |

## Flake outputs (target, M1 onward)

| Output | Names |
| --- | --- |
| `packages.<sys>` | `tracefinity`, `tracefinity-frontend`, `tracefinity-models` (FODs), `solidcraft`, `solidcraft-cli`, `outline2foam`, `outline2tray`, `tray2foam`, `gridfinity-plugin` |
| `apps.<sys>` | `tracefinity` (launcher with `--help`), `outline2foam`, `outline2tray`, `tray2foam`, `solidcraft-cli`, `openspec`, `slicer` |
| `checks.<sys>` | `tracefinity-package`, `tracefinity-surface`, `e2e-tracefinity`, `unit-outline2foam`, `openspec`, `shape`, `hooks` |
| `formatter.<sys>` | treefmt (nixfmt) |
| `devShells.<sys>` | python, openscad-unstable, git-hooks, statix, deadnix, openspec |

One nixpkgs input pinned by `flake.lock`. SolidCraft is a second input whose nixpkgs follows
ours; its own derivation builds Rust from source, so the first build is long and is cached by
the machine's binary cache afterwards.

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
- **RealityScan is Windows-only on AMD**, needs an Epic account and one GUI sign-in before
  headless runs, and exports meshes, not B-rep. Scale is not inherent to photogrammetry: a
  scale bar or typed distance is mandatory.
- **No STEP from our code** (no CadQuery/build123d in nixpkgs). SolidCraft covers STEP.
- **SolidCraft desktop GUI in WSLg is untested**; the documented WSL2 path is the headless
  CLI inside WSL, or the Windows app with an agent in WSL.

## Non-goals

Re-tracing (Tracefinity), a CAD kernel (SolidCraft), a layout web UI (`andymai/gridfinity-layout-tool`),
a slicing UI (existing slicers), photo processing beyond what the tracers do.

## Rust backend (r1)

```
backend/crates/
  core/    pure rules: depth_at, quantise_depth_up, clamp_pocket_depth, depth_bands, cap_bands
  geom/    Gridfinity shell, lip, magnets, pockets (flat and depth-banded), finger holes
           and bin-level channels (7 shapes), top-edge chamfers, binary STL, outline
           smoothing (Chaikin + Douglas-Peucker), multi-tool nesting
  store/   sqlite: Store, StoreError, MIGRATIONS (PRAGMA user_version)
  api/     axum: router(state), router_with_ui(state, dir), ApiError, the `sporvaerk` binary
ui/        Svelte 5 + Vite SPA: builds to dist/, served by the binary with --ui-dir
```

Dependencies point inward only: `api` -> `core` + `store`; `store` -> nothing but sqlite;
`core` -> serde + thiserror. The build splits in two derivations (`cargoArtifacts` from the
lockfile, then the workspace), so a source edit never recomputes a dependency.

## Flake outputs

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
