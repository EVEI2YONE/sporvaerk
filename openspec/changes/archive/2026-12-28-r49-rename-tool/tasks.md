# Tasks — r49-rename-tool

- [x] 1.1 Red: store tests — `a_tool_name_can_be_changed`, `renaming_a_missing_tool_is_not_found`, `a_trashed_tool_can_still_be_renamed`.
  prove: `cargo test --locked -p sporvaerk-store` → `error[E0599]: no method named rename_tool found for struct Store`, 3 errors.
- [x] 1.2 Red: api test — `a_tool_is_renamed_over_http` (trim, 200 with the tool, list carries it, blank 409, 9999 404).
  prove: the api red pass was not run before the handler: `cargo test -p sporvaerk-store` compiled only the store crate, so the api test was written red but first executed with the implementation in place — `cargo test --locked -p sporvaerk-api` → **46 passed**. The store red run (1.1) and the UI red run (1.5) are the red evidence for this change.
- [x] 1.3 Store: `rename_tool(id, name)` — `UPDATE tools SET name = ?1 WHERE id = ?2`, read back with `get_tool`, 0 rows → `StoreError::NotFound(id)`.
  prove: store **28 passed** (3 new).
- [x] 1.4 API: `POST /api/tools/{id}/name` — trim, blank 409, unknown 404, 200 with the updated tool; route registered beside `/restore`.
  prove: api **46 passed**; probe: `"   "` → 409, 9999 → 404, `"  Bahco  2101  "` → `Bahco  2101`.
- [x] 1.5 UI client + pure helpers: `renameTool(id, name)` in `api.ts`; `cleanName`, `shouldRename` in `home.ts` (red first).
  prove: `pnpm test` → 15 files / **185 passed** (2 new).
- [x] 1.6 `HomeStep.svelte`: transparent `button.card-open` (`tool-card`) under a pointer-events-none content layer; `button.card-name` (`name-{id}`) above it swaps to `input.name-input` (`rename-input-{id}`) focused and selected; Enter commits, Escape cancels, blur commits by `shouldRename`; the input sits above the open target so its clicks and keys never reach it. `App.svelte`: `onrename(id, name)` → `renameTool` then `upsert`.
  prove: `pnpm check` 0 errors 0 warnings; browser transcript below.
- [x] 1.7 Browser proof (5173, dev db): hit-test card/name/trash; name click opens the field; Enter commits and the API list shows the new name; Escape cancels with 0 POSTs; unchanged and blank Enter post nothing; blur commits; thumbnail and meta open the bin; trash still trashes and the probe is purged afterwards; dev db back to `tool 2`…`tool 5`.
  prove: browser transcript this turn.
- [x] 1.8 Docs + nix: `docs/manual-testing.md` (rename in the library paragraph, rename route), `ui/docs/design.md` (`HomeStep` + `api.ts` lines), `nix/ui.nix` PASS literal adds `cleanName`, `shouldRename`; bundle greps `rename-input-`.
  prove: grep.
- [x] 1.9 Change `r49-rename-tool`: proposal, design, tasks, `specs/backend/spec.md` (MODIFIED Storage + HTTP surface, ADDED rename route) and `specs/ui/spec.md` (MODIFIED home page, ADDED inline rename); every existing scenario name kept; prose under 500 chars.
  prove: `nix run .#openspec -- validate r49-rename-tool --strict` → `Change 'r49-rename-tool' is valid`.
- [x] 1.10 `nix fmt`, stage by name, `nix flake check --keep-going`, commit, archive, `validate --all --strict`, rebuild `ui/dist`, restart 8787, bundle carries `rename-input-`.
  prove: gate `running 12 flake checks` → `all checks passed!`; `validate --all --strict` 14/14; bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (store) | `cargo test --locked -p sporvaerk-store` | E0599 ×3 |
| Red first (UI) | `pnpm test -- home` | 2 failed: `cleanName` / `shouldRename` not a function |
| Store | `cargo test --locked -p sporvaerk-store` | 28 passed |
| API | `cargo test --locked -p sporvaerk-api` | 46 passed |
| UI suite | `pnpm test`; `pnpm check` | 15 files, 185 passed; 0/0 |
| Browser: hit targets | 5173 `elementFromPoint` | middle/thumb/meta → `tool-card`; name → `name-4`; trash → trash button |
| Browser: Enter / Esc / blur | 5173 | Enter POST `Bahco  2101`; Esc 0 POSTs; blur POST `tool 2`; blank/no-op 0 POSTs |
| Browser: open vs rename | 5173 | thumb and meta open the bin (`← Back to home`); name opens the field, bin closed |
| Browser: trash | 5173 | probe card leaves the library → `Trash (2)`, then purged |
| Gate | `nix flake check --keep-going` | `running 12 flake checks` → `all checks passed!` (treefmt, pre-commit, clippy, fmt, backend-tests, ui-tests, ui-build, openspec, devshell-hook, pins, backend-smoke) |
| Specs at the gate | `nix log .#checks.x86_64-linux.openspec` | 14 passed, 0 failed (14 items: 12 specs + m7a + the open r49 change) |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 passed, 0 failed (13 items: 12 specs + m7a) |
| Bundle | `ui/dist` rebuilt, 8787 restarted | carries `rename-input-`, `Click to rename` |
