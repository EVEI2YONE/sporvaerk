# r76-bin-view-fit: the bin view fits one screen

## Why

Opening a tool's bin view at 1920 × 1080 made the page 1447 px tall. The 2D plane is an SVG
with a viewBox and `height: 100%` inside a pane whose height is auto, so the SVG resolved to
its intrinsic aspect ratio — a 2 × 4 bin drew at ~1478 px tall — and that stretched the split
row to 1358 px, pushing the 3D view and the drawer footer off the screen.

## What Changes

- `ui/src/components/BinStep.svelte`: each pane holds its child in an absolutely positioned
  `.fill` (a grid) so the pane's height comes from the layout, never from its content; the
  placeholder centres in the pane.
- Specs: ADDED `ui` requirement "The bin view fits one screen".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The drawer's own height (already `calc(100vh - 100px)` with its own scroll) and the
  trace/home steps.
