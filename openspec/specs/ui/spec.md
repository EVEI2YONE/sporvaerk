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
