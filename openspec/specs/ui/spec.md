# ui Specification

## Purpose
The front end of sporvaerk: a Svelte 5 + Vite single-page app built to static assets and
served by the `sporvaerk` binary, which holds no domain rule of its own and is proven end
to end by the gate.

## Requirements

### Requirement: The UI is a static Svelte SPA served by the backend

The front end MUST be a Svelte 5 + TypeScript + Vite single-page app under `ui/` that builds
to static assets (`index.html` and `assets/`), with no Node process in production. The
flake MUST expose those assets as `packages.ui`, built with the pinned `nodejs_24` and
`pnpm_10` from a lockfile, as its own derivation.

#### Scenario: The build produces static assets

- **WHEN** `nix build .#ui` runs
- **THEN** the output contains `index.html` and `assets/*.js`, and the JS carries the app
  shell and the API URLs (`/api/tools`)

#### Scenario: The pure helpers are unit-tested

- **WHEN** `nix build .#checks.x86_64-linux.ui-tests` runs
- **THEN** vitest passes the station parser and depth formatter tests

### Requirement: The binary serves the UI with an SPA fallback

The backend MUST accept `--ui-dir DIR` (or `SPORVAERK_UI_DIR`). With it, `GET` of a path that
names a file in DIR returns that file with a content type; a navigation path (no dot) returns
`index.html`; `/api/*` paths never return HTML and an unknown one is a JSON 404; `..` path
segments are refused. Without the flag the binary serves the API only.

#### Scenario: An asset and a navigation are both served

- **WHEN** the packaged binary runs with `--ui-dir` and the client asks for `/` and its asset
- **THEN** `/` answers `text/html` and the asset answers with a JavaScript content type

#### Scenario: An unknown API path stays JSON

- **WHEN** the client asks for `/api/nope` on the UI-serving binary
- **THEN** the status is 404 and the body is JSON, not `index.html`

#### Scenario: Traversal is refused

- **WHEN** the client asks for a path containing `..`
- **THEN** the response is 400 or 404, never a file outside the UI directory

### Requirement: The UI holds no rule of its own

The UI MUST display pocket depths from the API response and MUST NOT re-implement the
`(t_max + t(u)) / 2` depth rule or the step quantisation in TypeScript.

#### Scenario: Depths come from the backend

- **WHEN** a profile is saved from the UI with station 0 at 33 mm and station 50 at 13 mm
  and step 2 mm
- **THEN** the UI shows the depths `34.0 / 24.0 mm` that the API returned

### Requirement: The UI is proven served by the gate

`checks.backend-smoke` MUST start the packaged binary with `--ui-dir` pointing at the built
UI and assert the page is served as `text/html`, a navigation path returns the app shell, and
an unknown API path is a JSON 404.

#### Scenario: The smoke check passes on the packaged binary

- **WHEN** `nix build .#checks.x86_64-linux.backend-smoke` runs
- **THEN** its PASS line names the UI served with SPA fallback and the JSON 404

### Requirement: A tool's outline can be attached from the UI

`POST /api/tools/{id}/outline` MUST store a traced outline (millimetres, the tool's own
frame) on a stored tool; `[]` clears it; one or two points MUST be refused with 409. The UI
MUST offer an outline box that parses JSON `{x, y}` / `[x, y]` / `{points}` or one "x y"
per line and saves it.

#### Scenario: A bare tool becomes bin-able from the UI

- **WHEN** a tool is created with no outline and then given a 40 × 20 outline
- **THEN** the outline is stored (4 points), `POST /api/tools/{id}/bin` answers a watertight
  `2x1` bin, and an outline of fewer than three points answers 409

#### Scenario: The parser refuses what it cannot read

- **WHEN** the outline box is given "broken", or two points, or a JSON point without numbers
- **THEN** the form reports the line or point that was wrong and saves nothing

### Requirement: The UI generates a bin and shows what the API proved

The UI MUST let the user generate the selected tool's bin with height units, cutout depth,
top chamfer, stacking lip and magnets; MUST show the volume, triangle count, grid and
watertightness from the response headers; MUST offer the STL for download; and MUST render
the same mesh in 3D. It MUST NOT compute any of those values itself.

#### Scenario: Generate, download and look at the bin

- **WHEN** a tool with an outline generates a bin
- **THEN** the panel shows the headers the API returned, the STL link downloads that mesh,
  and the 3D view draws it fitted to its bounding box

### Requirement: The UI ships sample outlines and a seeded demo path

The UI MUST carry real traced sample outlines (millimetres, the tool's frame) that the
create form can use, and the flake MUST expose `nix run .#demo-seed` (posting them through
the API) and `nix run .#serve` (the binary with the built SPA, flags forwarded).

#### Scenario: Seed and serve

- **WHEN** `nix run .#serve -- --port P --db D` runs and `nix run .#demo-seed -- http://127.0.0.1:P` posts
- **THEN** `/health` reports 3 tools, each with its outline, and each builds a watertight bin
