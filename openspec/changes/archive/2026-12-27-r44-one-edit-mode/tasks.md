# Tasks — r44-one-edit-mode

- [x] 1.1 Red: `edit.test.ts` gains 5 `pressTarget` tests (vertex reach wins, vertex beats a nearer edge, edge insert, far press null, 3-point ring), `shortcuts.test.ts` expects `v`/`V`/`a` → `edit` and a seven→six entry list, `editorTools.test.ts` expects modes `['edit','remove']` — all failed before the impl.
  prove: `pnpm test` → `pressTarget is not a function` ×5, `expected [ 'move', 'add', 'remove' ] to deeply equal [ 'edit', 'remove' ]`, `expected 'move' to be 'edit'`.
- [x] 1.2 `edit.ts`: `PressTarget` + `pressTarget(points, at, vertexReach, edgeReach)`; `midpoints()` removed with its test.
  prove: `pnpm test` → 160 passed / 14 files after the pure layer.
- [x] 1.3 `shortcuts.ts`: `move`+`add` collapse into `edit` with chords `[['V'], ['A']]`; `Esc` reads "Back to Edit". `editorTools.ts`: six tools — Edit (`edit-mode-edit`), Remove point (`edit-mode-remove`), Undo, Redo, Reset, Keys.
  prove: same suite; `grep` shows no `'move'`/`'add'` left in `ui/src`.
- [x] 1.4 `TraceStep.svelte`: `editMode: 'edit' | 'remove'` default `'edit'`; one `pressTargetAt` per press (vertex → grab-offset drag; edge → `insertPointOnEdge` + `grabDrag` in one history entry; else pan); Remove cuts on vertex only; midpoint dots and their CSS/effect/`panMoved` removed; hint text merged; dock + toolActive signature updated.
  prove: `pnpm check` → 0 errors 0 warnings; `pnpm test` → 158 passed.
- [x] 1.5 Browser proof on 5173 (fixture `tests/fixtures/a4-tool.jpg`, uploaded and traced, 49-point ring): dock six buttons with Edit pressed; drag moves a vertex (30, 6) px, one POST; a press 6 px from a vertex moves it (count 49→49, one POST); edge press inserts and drags (49→50, new point +18.18 px, one POST); one Undo → 49; `X` arms Remove (class `edit-point remove`), Esc/A/V return to Edit; `?` row reads `V or A Edit`; far press (446 px) pans, no insert, no POST; reach bands at 132%: inserts at 6–8 px, none at 12–15 px; `[data-testid^=outline-midpoint-]` count 0.
  prove: browser transcripts in this turn.
- [x] 1.6 Docs: `docs/manual-testing.md` dock paragraph rewritten (Edit default, Remove armed, Esc, pan), `ui/docs/design.md` `edit.ts` line, `ui/src/app.css` node comment and `--node-create` dropped, `nix/ui.nix` PASS literal `midpoints` → `pressTarget`.
  prove: grep shows no `Add point` / `Back to Move` / `node-create` / `midpoint` in `ui/src`, `nix/ui.nix`, `docs/manual-testing.md`.
- [x] 1.7 Change `r44-one-edit-mode` (ui: REMOVED one + MODIFIED four + ADDED one requirement, each prose under 500 chars measured before archiving), `openspec validate --strict`.
  prove: validate output.
- [x] 1.8 `nix fmt`, `nix flake check --keep-going`, commit named files only, archive, `validate --all --strict`, rebuild `ui/dist`, restart 8787, confirm the served bundle carries `Edit` and no `Add point`.
  prove: gate `all checks passed!`; bundle grep; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 158 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Dock | browser | `edit-mode-edit` pressed, `edit-mode-remove` not; no move/add ids |
| Vertex drag | browser | moved (30, 6) px, one POST `/api/traces/42/outline` |
| Near-vertex press | browser | vertex moved (10, 4) px, 49→49 points |
| Edge press | browser | 49→50, point at midpoint+18 px, one POST |
| Undo | browser | back to 49 |
| Remove / Esc / A / V | browser | Remove armed (`edit-point remove`), all return to Edit |
| Pan | browser | 446 px press: stage moved, no insert, no POST |
