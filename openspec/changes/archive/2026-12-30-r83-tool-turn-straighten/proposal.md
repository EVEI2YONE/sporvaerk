# r83-tool-turn-straighten: a stored tool's outline can be turned or straightened

## Why

The owner could see the Wera 26 RA-R leaning in the bin: its stored outline's long axis is
0.77 degrees off vertical. The trace straightens the long axis at trace time (r50), but this
tool was stored before that, and a point edit can tilt an outline again. The owner asked to
be able to turn the tool, and ideally for the program to notice it is not straight and fix
it.

## What Changes

- `sporvaerk-core::plumb`: `FrameTurn`, `frame_turn`, `straighten_turn`, `turn_ring`,
  `turn_cut` — turn a ring about its bounding-box centre and re-centre it, and the plumb
  straightening as a frame turn.
- `sporvaerk-api`: `POST /api/tools/{id}/turn` (`{deg}`) turns the stored outline (finger
  holes with it) and answers the tool; `POST /api/tools/{id}/straighten` turns the long axis
  plumb and answers `{tool, turned_deg}`. A tool with no outline is a 409.
- `ui`: the bin view's Tool group gains an **Outline** block — a Turn slider (-45..45 deg,
  0.1 deg steps) with a `?` tip, a **Turn** button, a **Straighten** button and the API's
  note. Either rebuilds the bin around the turned outline.
- Specs: ADDED `ui` "A stored tool's outline can be turned or straightened".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The trace step keeps its automatic plumb and offers no alignment control (r50).
- Turning a single placement on the board (the plane's turn handle already does quarter turns).
