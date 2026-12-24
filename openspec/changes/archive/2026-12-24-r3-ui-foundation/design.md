# Design — r3-ui-foundation

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Svelte 5 + Vite plain SPA, built static, served by axum | SvelteKit (needs a Node runtime in production); Datastar (server-driven HTML, its docs disallow canvas-heavy primary UI); React/Next (the legacy stack) | the build produces `dist/index.html` + `assets/*.js` with no server process: `ls $(nix build --print-out-paths .#ui)` |
| 2 | The UI holds no rule: depths come from `ProfileResponse.depths` | re-implementing `depth_at` in TypeScript (a second copy that will drift) | a depth shown in the UI is byte-equal to what `POST /thickness-profile` returned: proven by `backend-smoke` (34/24) and the API test |
| 3 | Styling: plain CSS custom properties in `app.css`, scoped component styles | Tailwind (another build plugin for a minimal UI) | `svelte-check` 0 errors/0 warnings; the built CSS is 2.4 kB |
| 4 | `--ui-dir` is a runtime flag; the binary without it is API-only | embedding `rust-embed` (every UI edit relinks the Rust package) | `checks.backend-smoke` starts the binary twice in one run: API-only then with `--ui-dir` |
| 5 | One `fetchPnpmDeps` hash; the UI build is its own derivation | putting the UI in the backend crate | editing `ui/src` leaves the backend `cargoArtifacts` drv and the backend package path unchanged |
| 6 | Dev: `pnpm dev` with a Vite proxy to `127.0.0.1:8787` | serving dev with axum in development | `vite.config.ts` proxy `/api` + `/health` |
| 7 | Tests: vitest for pure logic, `svelte-check` types; Playwright deferred until there is interaction to drive | browser e2e from day one | `checks.ui-tests` runs 6 vitest tests; the build check asserts the bundle strings |

## SPA fallback rule

`GET` a path that names a file → that file. A path without a dot (a navigation) → `index.html`.
`/api/*` → never HTML. A path with an extension that is not a file → 404. `..` segments are
refused. This is what keeps a typo'd `/api/foo` a JSON error while `/tools/7` loads the app.

## Why a profile form and not a 3D viewer first

The next milestone that depends on the 3D viewer is the bin editor, and it needs the
geometry pipeline (`sporvaerk-core` outline → pocket cutters) that does not exist yet. The
tool library screen exercises every seam the rest will use — the API client, the JSON shapes,
the build → package → serve path, the gate — and the 3D viewer lands with the editor.

## Rejected: a server-rendered UI from axum

The backend could render HTML with maud and add a Datastar script. Ruled out as in the
proposal: the dominant screens are an interactive canvas and a 3D viewport.
