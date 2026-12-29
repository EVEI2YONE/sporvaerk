# Tasks — r67-channel-depth

- [x] 1.1 Red (ui): `ui/src/lib/layoutState.test.ts` — `channelWithDepth(ch, 10)` sets the override and keeps the centre/shape; `channelWithDepth(ch, null)` clears it.
  prove: `pnpm test -- layoutState` → `Test Files 1 failed | 19 passed (20)`, `Tests 2 failed | 238 passed (240)`.
- [x] 1.2 `ui/src/lib/layoutState.ts` — `channelWithDepth`.
  prove: `pnpm test` → 20 files / 240 passed.
- [x] 1.3 Red (api): `a_non_positive_channel_depth_is_refused` — `depth_override` 0 and -2 answered 409 by `/api/bins/layout` and `/api/bins/nest`; a positive depth still builds.
  prove: `cargo test -p sporvaerk-api a_non_positive_channel_depth` → FAILED, `layout depth 0 refused: left 200 right 409`.
- [x] 1.4 API: `check_channel_depths` called by both `layout_bin` and `nest_bin`; a non-positive or non-finite `depth_override` is 409.
  prove: `cargo test -p sporvaerk-api a_non_positive_channel_depth` → 1 passed (57 filtered out).
- [x] 1.5 UI: `BinStep.svelte` channel row gains a **Depth (mm)** field (`data-testid="channel-depth"`), empty = no override.
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.6 Change `r67-channel-depth`: ui + geometry spec deltas, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- layoutState` | 2 failed / 238 passed; `channelWithDepth is not a function` |
| Red (api) | `cargo test -p sporvaerk-api a_non_positive_channel_depth` | FAILED: layout depth 0 answered 200 |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 240 passed; 0 errors 0 warnings |
| API suite | `cargo test -p sporvaerk-api a_non_positive_channel_depth` | 1 passed |
| Browser proof (add) | bin 2×4, Board group `+ Add channel` | `332,220.1 -> 328,810.2 mm³` (3,409.9 cut), depth field empty, width 40 |
| Browser proof (depth 10) | depth field → 10 | `330,515.1 mm³` (1,705.0 cut, half the depth) |
| Browser proof (clear) | depth field → empty | back to `328,810.2 mm³` |
| Restore | Remove the channel | back to `332,220.1 mm³`, 0 rows |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r67-channel-depth --yes` | archived as `2026-12-29-r67-channel-depth`; +0 added, ~2 modified |
