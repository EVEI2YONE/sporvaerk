# UI design

## What the UI owns

Rendering, input and client-side state for the tool library and the editors that follow.
It does not own any rule: a pocket depth, its step and its clamp are computed by
`sporvaerk-core` on the backend and returned by the API. The UI shows the numbers the API
gives it (`ProfileResponse.depths`); if it ever needs the rule before saving, the API grows
an endpoint rather than the UI growing a second implementation.

## Shape

```
App.svelte            header + layout; holds the tool list and the selected id
  ToolLibrary.svelte  list + create form; emits the new tool
  ToolDetail.svelte   a tool's stations and the profile form; emits the updated tool
lib/api.ts            fetch wrappers: listTools, createTool, setThicknessProfile
lib/stations.ts       parseStations, formatDepths — pure, unit-tested
```

The API base is the page origin. In production axum serves both the static assets and
`/api`; in dev Vite proxies `/api` and `/health` to `127.0.0.1:8787`.

## Build and serving

- `packages.ui` (nix/ui.nix) runs `pnpm build` with `pnpmDeps` from `fetchPnpmDeps` and
  installs `dist/` to `$out`. It is its own derivation: a UI edit rebuilds the assets, not
  the Rust binary.
- `sporvaerk --ui-dir <dir>` serves the directory at `/` with an SPA fallback (`index.html`
  for any path that is not a file and not `/api` or `/health`). Without `--ui-dir` the
  binary is API-only.
- `checks.ui-tests` runs vitest; `checks.ui-build` is the package build; the UI is proven
  served by the binary in `checks.backend-smoke` (see backend/docs/design.md).

## Why Svelte 5 + Vite (not SvelteKit, not Datastar)

Datastar is server-driven HTML over SSE; its own docs rule it out for canvas-heavy
primary-UI pages, which the bin editor and the 3D viewer are. SvelteKit would add a Node
server; the flake's requirement is no runtime package manager and one backend process. A
plain Vite SPA builds to static files that axum serves, and Threlte (Three.js for Svelte)
is the 3D viewer layer when it lands.

## Styling

Plain CSS with a few custom properties in `src/app.css`, scoped styles in each component.
No CSS framework: the complexity budget goes to the editors, not the stylesheet.
