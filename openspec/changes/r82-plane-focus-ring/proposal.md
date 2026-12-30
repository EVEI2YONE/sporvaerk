# r82-plane-focus-ring: the plane marks focus with its own dotted outline

## Why

Clicking a placed tool or a channel focuses its SVG control (`role="button" tabindex="0"`),
and Chrome then draws its default focus ring — `outline: auto 3px` in `#101010` — which in a
millimetre viewBox is 3 mm, about 12 px on screen, as a thick rounded box around the element's
bounding box. It stays until the click lands elsewhere. The owner read it as "the selected
outline is still far too thick".

## What Changes

- `ui/src/components/LayoutPlane.svelte`: `outline: none` on the focused pocket, channel and
  handles; keyboard focus shows through the element's own outline instead — the focused
  pocket or channel at its full-strength dotted stroke, a focused handle with a 2.5 px ring.
- Specs: ADDED `ui` "The plane's focus mark is its own dotted outline".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The drawer's form controls keep the app's `:focus-visible` outline.
- The 3D viewer's buttons.
