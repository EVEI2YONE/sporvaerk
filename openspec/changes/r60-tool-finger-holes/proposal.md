# r60-tool-finger-holes: a tool's finger holes can be set after it is created

## Why

The store persists finger holes (`tools.finger_holes`, `set_finger_holes`), the geometry cuts
them into a bin (`ToolPocket.finger_holes`), `POST /api/tools` accepts them on create and
`layout_bin` passes `&tool.finger_holes` into every pocket. What is missing is a way to change
them after the tool exists: no route sets them and the UI never edits a hole. On the legacy
app a tool's finger holes are edited in the tool editor and ride into every bin; on the Rust
rebuild a hole can only be set at creation, which the UI never does.

A hole at the tool's centre is inside the pocket and cuts nothing (the geometry suite says
so: "a hole in already-removed space cuts nothing"). The legacy app's answer was a **pinch
notch**: a 44 × 26 mm stadium straddling the middle of the tool's long edge, turned 0° for a
wide or square tool and 90° for a tall one. The UI's add action copies that rule.

## What Changes

- `POST /api/tools/{id}/finger-holes` — replaces the tool's finger holes with the posted list
  (`{"finger_holes": [Cut…]}`): every cut must be finite with `radius > 0` and positive
  width/height when given, else 409; a missing tool is 404; an empty list clears them; the
  answer is the updated tool.
- `ui/src/lib/holes.ts` — `notchAtLongEdge(outline)` returns the 44 × 26 stadium on the
  midpoint of the long edge (rotation 0 wide/square, 90 tall): the notch the add button posts.
- `ui/src/lib/api.ts` — `setFingerHoles(toolId, holes)`.
- The bin view's drawer Tool group gains a `Finger holes` list: a row per hole with a radius
  input and a remove button, `+ Add notch` and `Clear holes`; a change posts and regenerates
  the bin.
- Spec delta: geometry `A stored finger hole rides on its tool into the bin` gains the setter
  route; ui `The bin view's parameters live in a collapsible drawer` gains the holes list.
- `docs/manual-testing.md` names the route.

## Out of scope

- Per-hole shape/width/depth editing in the UI (the wire type carries them; the editor edits
  radius only and adds a stadium notch).
- Channels in the UI: `LayoutRequest` has no `channels` field, so the bin-level scoop needs a
  backend field first — its own change.
- Notch search (finding a notch in a traced outline automatically).
