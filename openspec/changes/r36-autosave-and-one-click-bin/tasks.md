# Tasks — r36-autosave-and-one-click-bin

- [x] 1.1 `ui/src/lib/outlineActions.ts` + test: one `generate` control while a ring is traced and picked; the Edit/Save/Continue states deleted.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test'` → 11 files, 100 passed; `outlineActions.test.ts` 4 tests.
- [x] 1.2 `ui/src/lib/home.ts` + test: `nextToolName(tools)` — first free `tool N`.
  prove: `home.test.ts` — `[]` → `tool 1`, `[tool 1, pliers]` → `tool 2`, `[Tool 1, ' tool 3 ']` → `tool 2`.
- [x] 1.3 `ui/src/components/TraceStep.svelte`: editor always on (`editing` derived); `queueSave`/`flushSave`/`generateNow`; hint reports `saving…` / `saved` / `not saved`; no Edit toggle, no Save button, no dirty note; `lastPosted` keeps zoom + undo on a save round-trip.
  prove: browser (dev 5173): a trace shows the dock + handles with no click; one drag → one `POST /api/traces/{id}/outline`, hint `saved`; Ctrl+Z after the save still steps back; Generate bin → `POST /api/tools` then bin view with a bin.
- [x] 1.4 `ui/src/App.svelte`: `generateFromTrace` stores the traced ring as `nextToolName(tools)` and builds the bin; `oncontinue` wired to it; `onoutline` ignores a stale save answer after a retrace.
  prove: browser — new tool named `tool N`, bin view shows the bin the API answered.
- [x] 1.5 Spec delta `r36-autosave-and-one-click-bin` (MODIFIED three requirements, REMOVED two) — prose under 500 chars.
  prove: `nix run .#openspec -- validate r36-autosave-and-one-click-bin --strict` → valid.
- [x] 1.6 Docs + nix: `docs/manual-testing.md` §2.3–2.4 and `ui/docs/design.md` match the always-on editor and one-click bin; `nix/ui.nix` `ui-build` greps `outline-actions` instead of `Edit outline points`.
  prove: `nix flake check --keep-going` → all checks passed!
- [x] 1.7 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed!; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed; archive commit.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Unit tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 11 files, 100 passed (outlineActions 4, home 12, edit 14, zoom 15, trace 19, shortcuts 7, …) |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| Bundle strings | grep of `ui/dist/assets/*.js` | every `ui-build` string present except `Edit outline points`, which is replaced by `outline-actions` |
| No toggle, no save | `grep` of `ui/src` | `outline-edit-toggle` absent, `Save outline` absent |
| Editor always on | browser screenshot (`scratch/r36/autosave.png`) | dock (Move/Add/Remove/Undo/Redo/Reset/Keys) + vertex handles present right after the trace; action row is one **Generate bin →** button |
| Generate bin | browser screenshot (`scratch/r36/bin.png`) | `tool 1`, `487233.3 mm³, 13940 triangles in a 3x4 grid`, STL link, 3D view |
| Gate | `nix flake check --keep-going` | all checks passed! |
