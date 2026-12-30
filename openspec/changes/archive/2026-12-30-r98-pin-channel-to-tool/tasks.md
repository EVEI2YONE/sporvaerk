# Tasks — r98-pin-channel-to-tool

- [x] 1.1 `Cut.pinned_to`; api carry + free; ui carry + select; tests.
- [x] 1.2 Spec deltas + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| core | `cargo test -p sporvaerk-core` | 47 passed (Cut literal carries pinned_to: None) |
| geom | `cargo test -p sporvaerk-geom` | 61 passed |
| api | `cargo test -p sporvaerk-api` | 109 passed, incl. `a_channel_pinned_to_a_tool_rides_its_move` (tool 2 -> 28.75, channel 12 -> 38.75) and `a_channel_pinned_to_a_tool_not_on_the_board_is_freed` (`pinned_to` null) |
| ui | `pnpm test`; `pnpm check` | 329 passed (carryPinnedChannels: free channel untouched; pinned shifts 8/10 with its tool; a quarter turn puts the channel 74 mm to the left with rotation 90; a channel pinned to another tool untouched); 0/0 |
| Live drawer | browser, bin 4 | `channel-pin` select with `nothing`, `Wera 26 RA-R`, `Bahco Snipe Nose Plier`; pinning it saved `"pinned_to":5` on the channel of bin 4 |
| Gate | `nix flake check --keep-going` | `all checks passed!` (a first run failed: `store` tests built `Cut` without the new field) |
| Spec | `nix run .#openspec -- validate r98-pin-channel-to-tool --strict` | valid (geometry 393, backend 327, ui 350) |
| Archive | `nix run .#openspec -- archive r98-pin-channel-to-tool --yes` | archived as `2026-12-30-r98-pin-channel-to-tool` |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The pin is one-way by construction: only the tool's move carries the channel.
- Removing the tool frees its channels instead of deleting them.
- No visual link on the plane between a pinned channel and its tool yet.
