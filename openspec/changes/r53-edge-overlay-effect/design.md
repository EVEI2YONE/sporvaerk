# Design — r53-edge-overlay-effect

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Recolour the existing overlay's material in place when only `mode` changes; rebuild only when `geometry` changes | rebuilding on any change (the current code, which reads `overlay` and re-triggers itself 1000 times); splitting into two effects where the second writes the state the first reads (same loop); `untrack` around the rebuild (hides the self-read and still pays a full `EdgesGeometry` per toggle) | browser: one drawer toggle spends ~0 ms in `BinViewer` and `effect_update_depth_exceeded` never fires; vitest: `recolorOverlay` moves the colour and keeps the geometry and material objects identical |
| 2 | Guard the self-write by reading `overlay` into a local *before* the write (`const prev = overlay`) and never re-reading the stash inside the same effect | `$effect.tracking()`/`untrack` (obscures the dependency); a version counter (a second piece of state to keep honest) | the browser console after a toggle: zero `effect_update_depth_exceeded`; profiler: no `EdgesGeometry` frames while the mode is unchanged |
| 3 | Keep both behaviours in the one effect (the geometry rebuild and the mode recolour) so the disposal ordering stays obvious: `disposeOverlay(prev)` first, then either rebuild or recolour | two effects with a shared `overlay` (order not guaranteed) | browser: toggling Edges → Solid → Edges recolours `#1e3d5c` ↔ `#5ab4de` on the same overlay object, one overlay in the scene, and the solid↔edges mesh colour follows |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The freeze is an effect loop | dev build 5173 console on drawer open | `Uncaught Svelte error: effect_update_depth_exceeded`; profiler 83 % `EdgesGeometry` inside `edgeOverlay` |
| After the fix | same toggle, profiler | see tasks.md Evidence |
