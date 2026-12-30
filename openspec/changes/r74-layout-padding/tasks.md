# Tasks — r74-layout-padding

- [ ] 1.1 Red tests first: the UI padding tests (drawer, board body, undo state) and the API padding tests.
  prove: `pnpm test -- drawer layoutState` fails; `cargo test -p sporvaerk-api padding` fails.
- [ ] 1.2 `sporvaerk-api`: `padding` on `LayoutRequest`, `BinBody`, `BinForToolQuery`; fit + channel keep-out; 409 on negative.
  prove: `cargo test -p sporvaerk-api padding` green.
- [ ] 1.3 `sporvaerk-store`: migration 12 -> 13, `BinDraft`/`Bin` field, SQL round trip.
  prove: `cargo test -p sporvaerk-store` green.
- [ ] 1.4 `ui/src/lib`: `PADDING_RANGE`, `cutoutSummary` padding, `BinOptions.padding`, `BinSaveBody.padding`, `BoardSnapshot.padding`, `binBody`, `sameBoard`, `sameBoardState`.
  prove: `pnpm test` green.
- [ ] 1.5 `BinStep.svelte`: Padding slider in the Cutout group, options/snapshot/adopt/applyBoard/undo.
  prove: `pnpm check` 0 errors 0 warnings.
- [ ] 1.6 Spec deltas + docs: `geometry`, `backend`, `ui` ADDED requirements; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r74-layout-padding --strict`.
- [ ] 1.7 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
