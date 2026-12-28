# Design — r51-edge-overlay

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Build the overlay in the app from the viewer's own reactive `geometry` state, through a pure helper `edgeOverlay(geometry, mode)` | keep `<Edges>` and force it with a `{#key geometry}` block (works, but hides the library defect and rebuilds the whole mesh subtree, losing the mesh's identity); rebuild the `EdgesGeometry` in place by mutating the child's `geometry` (reaches into threlte internals) | `viewer.test.ts`: two boxes of different size → overlays with each box's own bounds; browser probe: after a 2×4 → 3×5 change the `LineSegments` bounds equal the mesh bounds (`-62.8..62.8 × -104.8..104.8`) |
| 2 | One `$effect` owns the overlay: reads `geometry` and `mode`, builds `edgeOverlay`, returns a cleanup disposing the geometry and material | a `$derived` for the lines only (no disposal hook runs on the derived's replacement) | vitest `disposeOverlay` test; browser: solid↔edges toggle recolours the lines without a rebuild loop |
| 3 | Overlay mounted as a `<T is={overlay}>` sibling of the mesh inside the same rotated group, not a child of the mesh | a child of the mesh (the mesh's `geometry` prop update and the child attach are then ordered by threlte's effects, the original failure's neighbourhood) | same browser probe |
| 4 | Colours stay the legacy palette from the viewer (`SOLID_EDGE` solid mode, `SOLID` edges mode), passed as `mode` into the helper | reading the CSS token `--accent` from the helper (the 3D palette is the legacy preview's three.js colours, not the stylesheet) | `viewer.test.ts` colour assertions |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (UI) | `pnpm test -- viewer` before impl | see tasks |
| Gate | `nix flake check --keep-going` | see tasks |
