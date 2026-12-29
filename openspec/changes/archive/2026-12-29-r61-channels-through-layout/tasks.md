# Tasks — r61-channels-through-layout

- [x] 1.1 Red (api): `a_stored_bin_keeps_its_channels` (create with a channel, GET it back, replace with two) and `a_channel_centre_is_clamped_into_the_keep_out` (a channel on a free row cuts; a channel on the wall edge is clamped inside, bin watertight).
  prove: `cargo test -p sporvaerk-api a_stored_bin_keeps_its_channels` → FAILED, `Option::unwrap()` on None (no `channels` on the stored bin).
- [x] 1.2 Store: migration 11 → 12 `ALTER TABLE bins ADD COLUMN channels TEXT`; `BinDraft`/`Bin` gain `channels: Vec<Cut>`; `create_bin`, `replace_bin`, `row_to_bin`, `BIN_COLUMNS`.
  prove: `cargo test -p sporvaerk-store` → 30 passed (incl. the v9 migration rollback that now drops `bins.channels`).
- [x] 1.3 API: `LayoutRequest` / `BinBody` gain `channels`; `layout_bin` clamps each centre into the keep-out (`channel_centre_bounds`/`clamp_channel_centre`, same as nest) and passes to `BinSpec.channels`; `bin_draft` stores them.
  prove: `cargo test -p sporvaerk-api` → 55 passed.
- [x] 1.4 Red (ui): `ui/src/lib/layoutState.test.ts` — `channelAtBinCentre` (stadium 40×12 r6 at the grid centre), `channelsSummary` (0 → `no channels`, 1 → `1 channel`, 2 → `2 channels`), `binBody` carries channels.
  prove: `pnpm test -- layoutState` → `Test Files 1 failed | 18 passed (19)`, 5 failed.
- [x] 1.5 UI: `api.ts` (`BinOptions.channels`, `BinSaveBody.channels`), `layoutState.ts` (`BoardSnapshot.channels`, `sameChannels`, `binBody`, `channelAtBinCentre`, `channelsSummary`), `BinStep.svelte` Board group: channel rows (shape+size, Remove), `+ Add channel`, `Clear channels`; `adopt` restores a stored bin's channels.
  prove: `pnpm test` 19 files / 218 passed; `pnpm check` 0/0; browser proof — add 74,557,678.9 → 74,555,671.3 mm³ (2,007.6 mm³ cut), 1 row `stadium 40 × 12`, summary `1 channel`; remove → back to 74,557,678.9; reload → still 74,555,671.3 and 1 row (the store round-trip).
- [x] 1.6 Change `r61-channels-through-layout`: spec deltas (geometry + ui), validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (api) | `cargo test -p sporvaerk-api a_stored_bin_keeps_its_channels` | FAILED: `Option::unwrap()` on None (no channels on the bin) |
| Red (ui) | `pnpm test -- layoutState` | 1 file failed, 5 tests failed (helpers missing) |
| Store suite | `cargo test -p sporvaerk-store` | 30 passed (v9 rollback drops `bins.channels` too) |
| API suite | `cargo test -p sporvaerk-api` | 55 passed (2 new) |
| Workspace | `cargo test --manifest-path backend/Cargo.toml` | 55 + 40 + 49 + 30 + 24 passed |
| UI suite | `pnpm test`, `pnpm check` | 19 files / 218 passed; svelte-check 0/0 |
| Browser proof (add) | dev build, Wera bin 2×5, Board group | 74,557,678.9 → 74,555,671.3 mm³, 1 row, `stadium 40 × 12`, summary `1 channel` |
| Browser proof (remove) | Remove | back to 74,557,678.9 mm³, 0 rows, `no channels` |
| Browser proof (persist) | full page reload, reopen the tool | still 74,555,671.3 mm³ and 1 row (the store kept it) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (openspec-validate, backend-smoke, ui-build, ui-tests, clippy, fmt) |
| Archive | `nix run .#openspec -- archive r61-channels-through-layout --yes` | archived as `2026-12-29-r61-channels-through-layout`; `validate --all --strict` 15 passed, 0 failed |
