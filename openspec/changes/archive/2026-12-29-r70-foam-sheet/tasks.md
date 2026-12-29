# Tasks — r70-foam-sheet

- [x] 1.1 `backend/crates/api/src/foam.rs` — the sheet model and the ported legacy rules: `plan`, `check_separation`, `manifest`, `write_dxf`, `write_svg`, `RULERS`, `CHECK_STRIP_MM`.
  prove: `cargo test -p sporvaerk-api --lib foam` → 9 passed.
- [x] 1.2 `backend/crates/geom/src/bridge.rs` — `offset_points_outline` (the `Point`-facing clearance offset); `smooth.rs` re-exports `Point`.
  prove: the same suite compiles and passes.
- [x] 1.3 `backend/crates/api/src/foam_api.rs` + routes — `POST /api/foam/sheet`, `/api/foam/sheet.dxf`, `/api/foam/sheet.svg`; refusals 409.
  prove: 5 route tests in `lib.rs`; `cargo test -p sporvaerk-api --lib` 72 passed.
- [x] 1.4 `ui/src/lib/api.ts` — `FoamBody`, `FoamManifest`, `foamSheet`, `foamFile`; `ui/src/components/FoamStep.svelte`; `nav.ts` gains `foam`; `App.svelte` renders it; `HomeStep.svelte` gains the "Foam cut sheet" button.
  prove: `pnpm check` 0/0; `pnpm test` 20 files / 259 passed (nav tests updated to the new stops).
- [x] 1.5 Change `r70-foam-sheet`: specs/foam/spec.md delta, docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.
- [x] 1.6 Browser proof: home → Foam cut sheet → Generate → manifest summary + both downloads; a 409 shows its message.
  prove: browser run.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Parity | `cargo test -p sporvaerk-api --lib foam` | 9 passed |
| API | `cargo test -p sporvaerk-api --lib` | 72 passed, 0 failed |
| UI | `pnpm check`, `pnpm test` | 0 errors 0 warnings; 20 files / 259 passed |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r70-foam-sheet --yes` | archived as `2026-12-29-r70-foam-sheet`; +4 added, ~0 modified; `validate --all --strict` 13 passed, 0 failed |
