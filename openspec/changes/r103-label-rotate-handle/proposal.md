# r103-label-rotate-handle: a rotate handle for labels on the plane

## Why

Labels could only be turned by typing an angle in the drawer row; tools have a rotate handle
on the plane, and the owner asked for the same on labels.

## What Changes

- `LayoutPlane.svelte`: a rotate handle above each label (`label-rotate-N`), with its own
  `startLabelRotate`/`moveLabelRotate`/`endLabelRotate` state and preview, reusing
  `angleOf`, `normaliseDegrees`, `snapTurn` and `snapAngleTo`.
- Specs: ADDED ui requirement.

## Out of scope

- A rotation readout bubble (tools have one).
