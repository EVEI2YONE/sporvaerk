# Proposal — r12-ui-loop

## Why

The backend was proven by tests but nobody had seen a bin. The UI could only register tools:
`createTool` never sent an outline, so no bin could be generated from it, and there was no
STL download and no 3D view. This change makes the tool → bin loop drivable from the UI and
gives a tester a seeded, disposable database to judge the part with.

## What Changes

- **`POST /api/tools/{id}/outline`**: attach or replace a stored tool's traced outline (409
  for one or two points; `[]` clears it). `store.set_outline`.
- **UI**: an **Outline** box and a **Bin** panel on the selected tool — height units, cutout
  depth, top chamfer, stacking lip, magnets; **Generate bin** calls `POST /api/tools/{id}/bin`
  with those options and shows the volume, triangle count, grid and watertightness the
  response headers reported; **Download STL**; a Threlte 3D view of the same mesh.
- **`ui/src/lib/outline.ts`**: `parseOutline` (JSON `{x,y}` / `[x,y]` / `{points}`, or one
  "x y" per line), `outlineBox`, `formatBinInfo` — 7 vitest cases.
- **Fixtures**: three real traced outlines from the legacy install (their scale factor
  applied, centred on the tool) live in `ui/src/lib/samples.json`; the create form can use
  one, and `nix run .#demo-seed` seeds them into a fresh database through the API.
- **`nix run .#serve`**: the binary with the built SPA; flags after `--` reach the binary.
- **`docs/manual-testing.md`**: the run recipe, the JSON shapes, the two coordinate frames,
  and what counts as a defect.
- **devshell**: `nodejs_24` and `pnpm_10` so `cd ui && pnpm dev|test|build` works locally.
- **checks**: the smoke attaches an outline to a bare tool and builds its bin; the UI tests
  cover the outline parser; the bundle check looks for the bin panel strings.

## Impact

A tester can seed three real tools, generate their bins, download the STLs and look at them
in 3D — with nothing written into the repo or the home directory.

## Out of scope

Photo → outline tracing (no endpoint yet), a finger-hole or channel editor in the UI,
partial bins / inserts / text labels / half-grid bases, and the foam and tray outputs.
