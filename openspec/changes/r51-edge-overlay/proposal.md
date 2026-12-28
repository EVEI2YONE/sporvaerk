# r51-edge-overlay: the edge overlay is rebuilt with its mesh

## Why

After the bin changes size (a tool added or removed, the board refitted), the 3D view still
draws the edge lines of the bin it showed before: a wireframe lattice larger than the solid
around it. The mesh itself updates; only the overlay is stale, so the user sees "ghost"
geometry. The cause is `@threlte/extras`' `<Edges>` child: it derives the `EdgesGeometry`
from `useParent().current`, and `fromStore().current` only subscribes inside an effect, so
that derivation never sees the replacement geometry. The overlay keeps the first mesh it
was built from.

## What Changes

- `ui/src/lib/viewer.ts` — `edgeOverlay(geometry, mode)` builds a fresh `LineSegments` (30°
  `EdgesGeometry` + `LineBasicMaterial` in the mode's colour) from the given mesh geometry,
  and `disposeOverlay` frees it; pure enough for vitest in the node environment.
- `ui/src/components/BinViewer.svelte` — drops the `<Edges>` child of the mesh; an `$effect`
  reads the viewer's own `geometry` and `mode` state, builds the overlay and disposes it on
  re-run or unmount, and renders it with `<T is={overlay}>` as a child of the mesh group so
  it is always the current mesh's.
- `nix/ui.nix` — the ui-tests PASS literal names `edgeOverlay`; the bundle grep carries
  `edge-overlay`.

## Out of scope

- Other `@threlte` parent-context reads: the viewer uses `useParent` only through `<Edges>`
  (no other `<Edges>` or context-derived child), so no other component carries this
  pattern. A grep of `ui/src` for `<Edges` returns this one site.
- Shading, camera limits or the STL loader: unchanged.
