# Tasks — r29-point-editor-keys-and-drag

- [x] 1.1 `ui/src/lib/shortcuts.ts`: the point editor's shortcut table (`V`, `A`, `X`,
  `Del`/`Backspace`, `Ctrl+Z`, `Ctrl+Shift+Z`/`Ctrl+Y`, `Esc`, `?`), `matchPointShortcut`
  (`?` matched before the Shift guard), `isTypingTarget`.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test'` lists `src/lib/shortcuts.test.ts` ok.
- [x] 1.2 `ui/src/lib/history.ts`: `startHistory`, `record`, `undo`, `redo`, `current`,
  `canUndo`, `canRedo`, 50-entry bound, redo tail dropped on a new record.
  prove: the same run lists `src/lib/history.test.ts` ok.
- [x] 1.3 `ui/src/lib/zoom.ts`: `contentBoxOf` and its two tests.
  prove: `src/lib/zoom.test.ts` ok (15 tests).
- [x] 1.4 `ui/src/components/TraceStep.svelte`: one window key handler from the table; press
  within 16 CSS px grabs the point (no pan); the drag keeps the grab offset and records one
  history entry; Redo + Keys buttons; `?` list; pointer mapping and handle sizing from the
  content box.
  prove: browser on the dev server — drag pressed 7 px off a dot moves the point and keeps the
  offset (centre 6.99 px left of the cursor), view transform unchanged; `A`/`X`/`V` switch
  modes; arrows nudge 0.5 mm / 2 mm with Shift; `Del` removes; `Ctrl+Z`, `Ctrl+Shift+Z`,
  `Ctrl+Y` step through; `?` opens and Esc closes the list.
- [x] 1.5 `openspec/specs/ui/spec.md`: three added requirements (grab near a point, the
  keyboard shortcuts, content-box pointer mapping).
  prove: `nix run .#openspec -- validate --all --strict`.
- [x] 1.6 Gate: `nix flake check --keep-going`, `nix fmt`, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed!.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Unit tests for shortcuts, history and the content box | `nix develop -c bash -lc 'cd ui && pnpm test'` | 9 files, 84 passed (shortcuts 7, history 5, zoom 15) |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm run check'` | svelte-check 0 errors 0 warnings |
| Drag keeps the grab offset | browser: press 7 px right of point 1 at 100 %, drag (+40, +25) | point centre 6.99 px left of cursor, 0.01 px down; stage `translate(0px, 0px) scale(1)` unchanged |
| A missed press no longer pans | browser: press 7 px off a dot before the fix | before: came from the background pan; after: the point moves, transform unchanged |
| Keys | browser: A, X, V, arrows, Shift+Arrow, Delete, Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y, Esc, ? | mode buttons follow; 93.6,103.1 → 94.1,103.1 → 94.1,105.1 mm; Delete 94→93 points, Ctrl+Z back to 94; `?` lists all 8 rows, Esc closes |
| Gate | `nix flake check --keep-going` | all checks passed! (treefmt, pre-commit, openspec-validate, backend-smoke, ui-build, ui-tests) |
