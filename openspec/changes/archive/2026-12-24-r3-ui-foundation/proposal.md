# Proposal — r3-ui-foundation

## Why

The Rust backend serves a JSON API at `/health` and `/api/tools` but there is no browser UI.
The legacy Next.js app stays on `main`; the rebuild needs a UI that is minimal in
dependencies and code, owns the canvas-heavy editing that is coming (bin editor, 3D viewer),
and runs with no Node process in production — one Rust binary plus a browser.

Datastar was evaluated and ruled out by its own documentation: server-driven HTML over SSE
is explicitly not advised for "primary-UI element pages that are high in interaction
complexity (code editor, canvas-based editor)". A 60 fps drag cannot round-trip through the
server. Svelte 5 compiles away (no runtime framework), and its Threlte layer is the 3D
viewer path when that lands.

## What Changes

- **`ui/`** — Svelte 5 + TypeScript + Vite (plain SPA, not SvelteKit), plain CSS with custom
  properties, built to `dist/` static assets:
  - `src/App.svelte` — the shell: tool list, selected tool;
  - `src/components/ToolLibrary.svelte` — list and create tools;
  - `src/components/ToolDetail.svelte` — edit a tool's thickness stations and show the
    pocket depths the backend computed (the UI does not re-implement the depth rule);
  - `src/lib/api.ts` — the single place that knows the API's URLs and JSON shapes;
  - `src/lib/stations.ts` — pure profile-form helpers, unit-tested with vitest.
  - `ui/package.json`, `pnpm-lock.yaml`, `vite.config.ts` (dev proxy to the backend),
    `tsconfig.json`, `svelte.config.js`, `.npmrc`, `ui/README.md`, `ui/docs/design.md`.
- **`nix/ui.nix`** — `packages.ui`: `fetchPnpmDeps` + `pnpmConfigHook` with `nodejs_24` and
  `pnpm_10` from the pin, `pnpm run build`, installs `dist/`. `packages.ui-pnpm-deps` is the
  dependency tree. `checks.ui-tests` (vitest) and `checks.ui-build` (bundle assertions).
- **Backend** — `--ui-dir DIR` / `SPORVAERK_UI_DIR` serves the static build at `/` with an
  SPA fallback; `/api/*` and `/health` keep their routes, and an unknown API path stays a
  JSON 404 rather than HTML. Path traversal is refused. No `--ui-dir` keeps API-only mode.

## Impact

New top-level domain `ui/` with its own README and `docs/`. No backend API change: the
existing routes are reused as they are. Two new packages and two new checks; the gate goes
from 9 to 11 checks.
