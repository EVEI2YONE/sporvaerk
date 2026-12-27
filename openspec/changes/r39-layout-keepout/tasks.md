# Tasks — r39-layout-keepout

- [x] 1.1 Red: `ui/src/lib/layoutMulti.test.ts` (new file — `layout.test.ts` stays r37's 10 tests) for `interiorBounds`, the inset-aware `clampPlacement`/`dragPlacement`/`turnPlacement`, `clampPlacements`, `parseInset`, `parsePlacements` — 10 of 12 failed before the helpers existed.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test -- layoutMulti'` → failed with `is not a function`.
- [x] 1.2 Red: api test `a_bin_answer_reports_the_inset_its_cut_kept` — lip on `2.6000`, lip off `1.6000` on `/api/bins/layout` and on `/api/tools/{id}/bin`.
  prove: `cargo test --locked -p sporvaerk-api` before the header → test failed on the missing header.
- [x] 1.3 Backend: hoist `inset` in `layout_bin`, add `x-sporvaerk-inset-mm` to the layout and single-tool header lists.
  prove: `cargo test --locked -p sporvaerk-api` → 39 passed.
- [x] 1.4 `ui/src/lib/layout.ts`: `interiorBounds`, optional trailing `insetMm` on the three existing helpers (default 0), `clampPlacements`, `parseInset`, `parsePlacements`; `ui/src/lib/api.ts` `BinInfo.placements`/`inset` read from the headers.
  prove: `pnpm test` → 13 files, 122 passed; `pnpm check` → 0/0.
- [x] 1.5 Docs + nix: `ui/docs/design.md` line, `docs/manual-testing.md` curl note, `nix/ui.nix` PASS literal adds `clampPlacements, parsePlacements`.
  prove: `nix fmt` → 0 changed; `ui-build` passes in the gate.
- [x] 1.6 Live proof on 8787 after `--release` rebuild + restart: all four curls answer the inset the cut kept.
  prove: `x-sporvaerk-inset-mm: 2.6000` (lip on, both routes) and `1.6000` (lip off, both routes).
- [x] 1.7 Change `r39-layout-keepout` (geometry: ADDED "A bin answer reports the inset its cut kept"), validate, gate, commit, archive, `validate --all --strict`.
  prove: `openspec validate r39-layout-keepout --strict` → valid; `nix flake check --keep-going` → all checks passed!; `validate --all --strict` → 13 passed; tree clean.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (UI) | `pnpm test -- layoutMulti` | 10 failed / 2 passed before the helpers |
| UI suite | `pnpm test` | 13 files, 122 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Backend | `cargo test --locked -p sporvaerk-api` | 39 passed |
| Clippy | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| Curl lip on | layout + `/bin`, `stacking_lip` default | `2.6000` both |
| Curl lip off | `stacking_lip: false` | `1.6000` both |
