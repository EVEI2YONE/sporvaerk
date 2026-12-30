# Design — r85-turn-snap-window

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Shrink the window to 2 degrees (`TURN_SNAP_DEG`) | a 4-5 degree window (still a visible minimum turn); "magnet" hysteresis that only releases far from the target (a drag from a snapped angle is still stuck); a window in millimetres of pointer travel (varies with the tool's size) | `snapTurn` tests: 3 -> 3, 4 -> 4, 1.7 -> 0, 88 -> 90, 89 -> 90, 358 -> 0; browser drag to 4 degrees keeps 4 |
| 2 | Keep the stateless snap (each pointer move snaps the raw angle) | stateful hysteresis | browser: drag from 0 to 4 degrees lands on 4; to 1.5 lands on 0 |
| 3 | The scenario header keeps its r84 name ("A turn snaps inside the 7-degree window") | renaming the scenario (rejected: the openspec validator refuses a MODIFIED block that drops a current scenario name, and REMOVED + ADDED of the same requirement is refused too); REMOVED + ADDED under a new requirement name (loses the requirement's continuity for a wording fix) | `validate r85-turn-snap-window --strict` is valid with the old scenario name kept; its body states the 2-degree window |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | r84 browser run | a drag to 4-5 degrees snapped back to 0; the smallest reachable turn was 7 |
| Red | `pnpm test -- snapTurn` | `expected 0 to be 3` (and 4) under the 7-degree window |
| After | see tasks.md | |
