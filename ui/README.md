# ui/

The front end: Svelte 5 + TypeScript + Vite, built to static assets and served by the
`sporvaerk` backend on the same origin. No Node process runs in production.

| Path | Holds |
| --- | --- |
| `src/App.svelte` | the shell: header, tool library, selected tool |
| `src/components/ToolLibrary.svelte` | list tools, create a tool |
| `src/components/ToolDetail.svelte` | show a tool, edit its thickness profile, show the depths the API computed |
| `src/lib/api.ts` | the only place that knows the backend's URLs and JSON shapes |
| `src/lib/stations.ts` | pure helpers for the profile form (parse stations, format depths) |
| `src/lib/outline.ts` | pure helpers for the outline box and the bin info line |
| `src/lib/samples.json` | three real traced outlines (the legacy install's, scaled), the sample picker and the demo seed |
| `src/components/BinPanel.svelte` | the outline box and the bin form: generate, info line, download |
| `src/components/BinViewer.svelte` | the 3D view of a generated STL (Threlte + three's STLLoader) |
| `docs/design.md` | what the UI owns, the rules, and how it is built |

## Develop

```bash
nix develop              # or: direnv allow, once
cd ui
pnpm install             # once (node_modules is gitignored)
pnpm dev                 # Vite on 127.0.0.1:5173, /api and /health proxied to 127.0.0.1:8787
pnpm test                # vitest
pnpm check               # svelte-check (types)
pnpm build               # dist/ (static assets)
```

Run the backend alongside with `cargo run -- --port 8787 --db /tmp/sporvaerk.db` and
`nix build .#ui` (or `pnpm build`) then:

```bash
sporvaerk --port 8787 --ui-dir ui/dist
```
