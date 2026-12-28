# r52-bin-drawer — the bin view is a collapsible settings drawer beside the panes

## Why

The Rust bin view stacks the bin form, the board bar, the mesh stats, the 2D/3D split, the
outline editor and a thickness-profile panel beneath it as flat cards on one scrolling page.
The owner asked for the older Python app's shape: a collapsible side drawer (a sidebar that
hides) holding every relevant parameter, grouped into sections that hide when not relevant,
with the 2D layout and 3D view beside it taking the remaining width.

## What Changes

- `ui/src/lib/drawer.ts` — pure helpers: `dimensionsSummary`, `cutoutSummary`, `baseSummary`,
  `boardSummary`, `toolSummary`, `CLEARANCE_PRESETS` (Snug 0.5 / Standard 1.0 / Loose 2.0 /
  Roomy 3.0 mm) and `activeClearancePreset`. Pinned by `drawer.test.ts` (red first).
- `ui/src/components/BinStep.svelte` — restructured: a `Bin settings` drawer on the left
  (collapsible to a 40 px rail via the `drawer-toggle` button), grouped as `details` sections:
  Tools list, **Dimensions** (height units, grid readout), **Cutout** (depth, clearance and
  its chips, top chamfer), **Base** (stacking lip, magnets), **Board** (placed tools, `+`
  buttons, Fit grid, New bin, Snap), **Tool** (thickness profile with stations, step, Save
  profile; the outline editor nested inside). Each section carries a resolved-value summary in
  its `summary` row so a collapsed group still reports what it decided. The right side is the
  workspace: the tool meta line, the mesh stats and STL link, and the 2D plane beside the 3D
  viewer, both filling the viewport height. `Generate bin` stays in the drawer footer, as does
  the busy state.
- `ui/src/components/ToolDetail.svelte` — removed; the profile form lives in the drawer's Tool
  group.
- `ui/src/App.svelte` — the tool list aside is gone from the bin step; `BinStep` receives
  `onselect` and renders the list in its Tools group. `ToolDetail` is no longer imported.
- `ui/src/lib/api.ts` — `BinOptions` gains `clearance`, which the API already accepts
  (`clearance` on `/api/tools/{id}/bin` and `/api/bins/layout`).
- `nix/ui.nix` — the ui-tests PASS literal names the drawer helpers; bundle greps carry
  `Bin settings`, `drawer-toggle` and `clearance-preset-`.
- Docs: `ui/docs/design.md`, `docs/manual-testing.md`.

## Out of scope

- No backend change: every option the drawer exposes is already honoured by
  `/api/bins/layout` (`height_units`, `cutout_depth`, `clearance`, `cutout_chamfer`, `magnets`,
  `stacking_lip`) or `/api/tools/{id}/thickness-profile`. Controls the backend does not honour
  yet (magnet diameter/depth, half-grid base, raise lip, contrast insert, auto-size toggle,
  orientation) are not shown; the drawer grows them when the API does.
- The `r50-plumb-trace` open change is untouched (it predates this work and has no delta).
- No change to the 2D plane's geometry rules, the 3D viewer's camera, or the trace workbench
  inspector (which already has collapsible sections).
