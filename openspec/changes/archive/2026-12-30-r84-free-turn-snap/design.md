# Design — r84-free-turn-snap

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Snap against the **bin**: targets are 0/90/180/270 of the placement's rotation | snapping against the tool's own outline axis (hides a crooked outline; straightening the outline later tilts the placement); snapping against the tool's stored frame (same as the bin for a plumb outline, no gain) | browser: a drag to 88 degrees lands on 90, to 37 stays 37 |
| 2 | The 7-degree window and Shift-for-free are the legacy app's rule (`openspec/specs/tracefinity` "Rotating a tool snaps to quarter turns") | a wider window (fights the user); no Shift escape (no way to sit at 87) | `snapTurn` tests: 88→90, 83→83, 1.7→0, 358→0, 11.3→11.3, Shift keeps 88 |
| 3 | A click (press and release without moving) still turns 90 degrees; a drag turns freely | every press becomes a drag (the quick quarter turn is lost) | browser: click the handle → rotation +90; drag → the dragged angle |
| 4 | The angle shows in whole degrees beside the handle while the drag runs (`turn-readout-<id>`) | no readout (the owner cannot tell where the snap sits) | browser: text present during the drag, gone after release |
| 5 | `halfExtent` becomes the rotated bounding box (exact at any angle) instead of a quarter-turn swap | keeping the swap (a 30-degree tool's clamp is wrong) | `halfExtent` tests: 45° → 21.21/21.21, 30° → 22.32/18.66 |
| 6 | The API accepts any finite angle and normalises into [0, 360); the geometry already rotates the ring by the placement's rotation | keeping the quarter-turn refusal and rotating in the UI (the UI holds no rule) | API tests: layout at 30° → 200 watertight, rotations header carries 30; stored bin reads back 30 |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (UI) | `pnpm test -- snapTurn` | `(0 , snapTurn) is not a function`; `halfExtent turns with a free angle: expected 20 to be close to 21.21` |
| Red (API) | `cargo test -p sporvaerk-api a_free_angle a_stored_bin_keeps` | both FAILED: 409 "not a whole quarter turn" |
| After | see tasks.md | |
