# r53-edge-overlay-effect — the edge overlay stops re-triggering itself

## Why

Opening or closing the bin view's settings drawer (or any re-render of the bin view) froze
the browser for ~13 seconds on a 17 876-triangle bin. The cause is not layout: the viewer's
edge-overlay `$effect` reads `overlay` while writing it, so every pass the rebuilt
`LineSegments` invalidates the same effect and Svelte runs it again until its 1000-flush
guard aborts with `effect_update_depth_exceeded` (measured on the dev build; on the
production build the same loop ran 13.5 s inside one click before the guard fired). Each
loop iteration rebuilds `EdgesGeometry` over the whole mesh, so the cost is 1000 ×
`EdgesGeometry` per drawer toggle.

The mode change has nothing to do with the geometry: it only needs the line material
recoloured. Recolouring in place removes the effect's self-write and the whole loop.

## What Changes

- `ui/src/lib/viewer.ts` — `recolorOverlay(lines, mode)` sets the material colour in place;
  the doc comment records why a rebuild inside the effect is an infinite loop.
- `ui/src/components/BinViewer.svelte` — the overlay `$effect` builds a new overlay only
  when the mesh geometry changes and calls `recolorOverlay` when only `mode` changes.
- `ui/src/lib/viewer.test.ts` — the two new `recolorOverlay` tests (red first).
- `nix/ui.nix` — the ui-tests PASS literal lists `recolorOverlay`.

## Out of scope

- No layout, CSS or drawer change: the drawer toggle's cost is a symptom, not a cause.
- The other `$effect`s in `TraceStep.svelte` were read and compare a value before writing
  (last-seen guard), so they cannot loop; no change.
- The `r50-plumb-trace` open change is untouched.
