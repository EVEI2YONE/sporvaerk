# Design — r78-plane-layering-reset

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Draw the channels after the placed tools, so SVG paint order and pointer hit-testing put the channel on top | a separate z-index pass with `pointer-events` toggles (the DOM order already is the layer order) | browser: `channel-0` follows `placed-*` in document order; `elementFromPoint` over the overlap names `channel` |
| 2 | Remember, per element, the position before its last move: a drag or turn overwrites it, the first nudge of a burst sets it and the rest of the burst keeps it (800 ms gap) | remembering every nudge (a reset would undo 0.5 mm); a fixed "original at load" (an accidental move after a deliberate one would lose the deliberate spot) | unit tests on `rememberMove`/`rememberNudge`; browser: nudge ×3 then reset returns to the start |
| 3 | The reset handle only exists while a position is remembered (it appears after a move and disappears after the reset) | an always-visible handle (clutter, and a no-op before any move) | browser: no `reset-*` on a fresh board; one after a move; gone after reset |
| 4 | Reset restores the whole placement (x, y and quarter turn) / the whole channel cut | position only (a turn would stick) | browser: rotate then reset returns the pocket to its old centre and turn |
| 5 | Remembered positions are pruned when an element leaves the board | keeping them (a re-added tool id would offer a stale reset) | `prune` unit test; the component effect |
| 6 | The reset handle is a third handle on the tool's right edge (between turn and remove) and a handle to the right of the channel | a drawer button per element (far from the mistake) | screenshot |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | channels before `placed-*` in the DOM; no reset handles |
| After | browser | see tasks.md |
