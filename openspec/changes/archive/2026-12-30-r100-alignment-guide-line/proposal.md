# r100-alignment-guide-line: the guide is a line you can see

## Why

r99 snapped a Ctrl drag to other objects' lines but drew the guide under the pockets at 1 px,
so nothing apparent showed where the snap was. The owner asked for an apparent thin line at
the line it snaps or aligns to.

## What Changes

- `LayoutPlane.svelte`: the guide block moves after every other element (painted on top) and
  becomes a soft 6 px glow under a 1.25 px dashed line; Shift's locked axis pushes its line
  into the same list; the lines clear on release.
- Specs: ADDED ui requirement.

## Out of scope

- A guide for the rotation snap; a line between the two aligned points only.
