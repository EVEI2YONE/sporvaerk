# Tasks — r71-tray-generators

- [x] 1.1 `backend/crates/api/src/tray.rs` — `choose_bin`, `height_units`, `pocket_svg`, `pocket_centre`, `tray_spec`, `tray_pockets`, `manifest`.
  prove: `cargo test -p sporvaerk-api --lib tray` → 9 passed.
- [x] 1.2 `backend/crates/api/src/tray2foam.rs` — `read_tray_manifest`, `read_pocket_svg`, `sheet_from_tray`, `tray_foam_manifest`/`dxf`/`svg`.
  prove: `cargo test -p sporvaerk-api --lib tray2foam` → 10 passed.
- [x] 1.3 Routes: `POST /api/tray/manifest`, `/api/tray/stl` (headers: cells, units, outer mm, pockets), `/api/tray/pocket/{i}`, and `POST /api/tray2foam/sheet`, `/sheet.dxf`, `/sheet.svg`.
  prove: `cargo test -p sporvaerk-api --lib` → 91 passed; clippy clean.
- [x] 1.4 UI: `ui/src/lib/api.ts` tray + tray2foam clients; `ui/src/components/TrayStep.svelte`; `nav.ts` gains `tray`; `App.svelte` renders it; `HomeStep.svelte` gains the "Gridfinity tray" button.
  prove: `pnpm check` 0/0; `pnpm test` 259 passed (nav tests updated).
- [x] 1.5 Change `r71-tray-generators`: specs/tray/spec.md delta, docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.
- [x] 1.6 Browser proof: home → Gridfinity tray → Plan tray → summary + STL link; Build foam sheet → DXF/SVG links; a refusal shows its message.
  prove: browser run.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Parity | `cargo test -p sporvaerk-api --lib tray` / `tray2foam` | 9 + 10 passed |
| API | `cargo test -p sporvaerk-api --lib` | 91 passed, 0 failed |
| UI | `pnpm check`, `pnpm test` | 0 errors 0 warnings; 259 passed |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r71-tray-generators --yes` | archived as `2026-12-29-r71-tray-generators`; +6 added, ~0 modified; `validate --all --strict` 14 passed, 0 failed |
