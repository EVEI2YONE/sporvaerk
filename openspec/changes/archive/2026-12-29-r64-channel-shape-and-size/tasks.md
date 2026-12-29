# Tasks — r64-channel-shape-and-size

- [x] 1.1 Red (ui): `ui/src/lib/layoutState.test.ts` — `channelWithShape(channel, 'circle')` keeps (x, y) and `depth_override`, sets `corner_radius` 6 and clears width/height; `channelWithShape(channel, 'rectangle')` keeps width/height; `channelWithSize(channel, 'width', 60)` changes only the width.
  prove: `pnpm test -- layoutState` → `Tests 3 failed | 228 passed (231)`, `channelWithShape is not a function`.
- [x] 1.2 `ui/src/lib/layoutState.ts` — `channelWithShape` (delegates to `holeShape.cutWithShape`), `channelWithSize`.
  prove: `pnpm test` → `Test Files 20 passed (20)`, `Tests 231 passed (231)`.
- [x] 1.3 UI: `BinStep.svelte` Board group — channel row shape `<select data-testid="channel-shape-select">`, width (`channel-width`) and height (`channel-height`) fields for extent shapes, `channel-shape` summary for radius shapes; every change posts the board and regenerates the bin.
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.4 Change `r64-channel-shape-and-size`: ui spec delta, docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- layoutState` | 3 failed / 228 passed; `channelWithShape is not a function` |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 231 passed; 0 errors 0 warnings |
| Browser proof (add) | dev build, Wera bin 2×5, Board group | `+ Add channel` → `74,555,671.3 mm³`, select `stadium` of 7 options, width 40 height 12 |
| Browser proof (shape) | select → `circle` | `74,557,307.6 mm³`, summary `circle r6`, width/height fields gone |
| Browser proof (shape + size) | select → `rectangle`, width → 60 | rectangle with width 12 height 12 → `74,556,416.2 mm³`; width 60 → `74,553,978.3 mm³`, height 12 |
| Restore | Remove the channel | back to `74,557,678.9 mm³`, 0 rows |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r64-channel-shape-and-size --yes` | archived as `2026-12-29-r64-channel-shape-and-size`; +0 added, ~1 modified |
