# Tasks — r87-remove-cuts

- [x] 1.1 `LayoutPlane.svelte`: channel remove handle + `onremovechannel`; `BinStep.svelte`: wire it, open Board and Tool, Finger holes at the top of the Tool group.
  prove: browser below.
- [x] 1.2 Spec deltas + docs.
  prove: `nix run .#openspec -- validate r87-remove-cuts --strict` -> valid.
- [x] 1.3 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | `sec-board` and `sec-tool` closed on load; a channel had no remove handle on the plane; the Finger holes block sat 454 px below the fold |
| Groups open | browser, fresh load | `sec-board` open, `sec-tool` open, `sec-cutout` still open; 2 channel rows, `channel-remove` per row, `clear-channels` present, `add-notch` and `clear-holes` reachable |
| Plane handles | browser | `channel-remove-0`, `channel-remove-1` beside the two channels (plus the pocket's own `remove-5`) |
| Channel removed from the plane | add a channel (pill), press `channel-remove-2` | 3 channels -> 2; handles back to `channel-remove-0/1`; rows 3 -> 2 |
| Finger hole removed | press `add-notch`, then `hole-remove` | 1 hole row with Remove + Clear holes -> `No finger holes yet` |
| Reorder | browser, drawer body 1513 px in 895 px | Finger holes heading 954 px from the body top (was 1349); 60 px below the fold |
| Board left as found | after the runs | the two channels the owner had, no finger holes |
| UI | `pnpm test`; `pnpm check`; `pnpm build` | 293 passed; svelte-check 0/0; built |
| Validate | `nix run .#openspec -- validate r87-remove-cuts --strict` | `Change 'r87-remove-cuts' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r87-remove-cuts --yes` | archived as `2026-12-30-r87-remove-cuts`; ui ~2 modified |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The controls existed before (the drawer's channel rows and hole rows with Remove and the Clear
  buttons); they were hidden because the Board and Tool groups opened closed, and a channel had
  no handle on the plane.
- The channel's remove handle sits at (right edge + 5, centre + 9) mm, below its reset handle,
  and scales with the zoom like the other handles.
