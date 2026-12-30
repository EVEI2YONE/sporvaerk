# r88-remove-hover-highlight: a hovered remove handle lights what it would remove

## Why

The remove handles on the 2D plane turn danger-red on hover, but nothing said which pocket or
channel the press would take off the board — on a crowded board (overlapping pockets, channels
above them) the target was a guess. The owner asked for the element to highlight along with
the handle.

## What Changes

- `ui/src/components/LayoutPlane.svelte`: `doomed` state set by `pointerenter`/`pointerleave`
  on the pocket and channel remove handles; the pocket path and the channel rect take a
  `doomed` class (danger fill tint, solid danger outline, dashes off).
- Specs: ADDED `ui` "A hovered remove handle highlights what it would remove".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The reset, turn and rotate handles (their targets are the element they sit on).
- The drawer's Remove buttons (their row names the item).
