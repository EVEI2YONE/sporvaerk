# Tasks — r45-midpoint-dots

- [x] 1.1 Restore from `077e0e1`, not retyped: `midpoints()` in `edit.ts` with its doc comment, its `describe('midpoints')` block (2 tests) and import in `edit.test.ts`, the `editMidpoints` derived + `{#each editMidpoints}` circle block + `.edit-point.midpoint` rule in `TraceStep.svelte`, `--node-create: #22c55e` and its comment in `app.css`, `midpoints` back in the `nix/ui.nix` PASS literal alongside `pressTarget`, the `docs/manual-testing.md` dot sentence and `ui/docs/design.md` `edit.ts` line.
  prove: `pnpm test` → 160 passed; `pnpm check` → 0/0.
- [x] 1.2 Measure the gap before claiming the dots work: at fit zoom 37 of 49 dot centres sit inside the 16 px vertex reach (dots 1, 2, 3, 5, 6 within 0.8–1.2 px of a vertex), so a press on them grabbed the neighbouring vertex — the dots would have been decoration only.
  prove: browser measurement (`blockedCount: 37 of 49`).
- [x] 1.3 Red: 3 tests for a midpoint target in `pressTarget` — a press 0.3 px off a midpoint returns `{kind:'midpoint', …}`, a midpoint beats a vertex only when nearer, and with no `dotReach` the vertex keeps priority.
  prove: `pnpm test -- edit` → 2 failed: `expected { kind: 'edge' … } to deeply equal { kind: 'midpoint' … }`, `expected 'vertex' to be 'midpoint'`.
- [x] 1.4 `edit.ts`: `PressTarget` gains `{ kind: 'midpoint'; index; at }`; `pressTarget(points, at, vertexReach, edgeReach, dotReach = 0)` picks the nearer of vertex and midpoint, then falls back to edge, then null. `TraceStep.svelte`: `EDIT_DOT_PX = 8`, `dotReach` = `imageLength(EDIT_DOT_PX, …)` in Edit mode and 0 otherwise; a midpoint target inserts at `target.at` and drags in the same gesture (existing branch covers `kind !== 'vertex'`).
  prove: `pnpm test` → **163 passed / 14 files**; `pnpm check` → 0 errors 0 warnings.
- [x] 1.5 Browser proof (5173, fixture `tests/fixtures/a4-tool.jpg`, live trace id 47, 49-point ring): dots drawn (49 for 49 points, `rgb(34, 197, 94)`, `pointer-events: none`, 0.62 × vertex width); press dot 20 → 49→50, new point at `dx 0, dy 0` from the dot, one `POST /api/traces/47/outline`; one undo → 49; press dot 48 (0.2 px from a vertex) → 49→50 inserted; press 6 px along the ring from vertex 0 → vertex moved 10 px, count 49→49; `X` → 0 dots and `edit-mode-remove` pressed; Esc → 49 dots and `edit-mode-edit` pressed.
  prove: browser transcripts this turn.
- [x] 1.6 Change `r45-midpoint-dots`: proposal states plainly that r44 removed the dots unasked, `design.md` has the decision rows, spec delta = MODIFIED *One press edits* + ADDED *The editor marks every edge midpoint in Edit mode*; r44's archive left untouched.
  prove: `openspec validate r45-midpoint-dots --strict` → valid; `validate --all --strict` → 13 passed.
- [x] 1.7 `nix fmt`, `nix flake check --keep-going`, commit named files, archive, rebuild `ui/dist`, restart 8787, served bundle carries `midpoint`.
  prove: gate `all checks passed!`; bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 163 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Dots drawn | browser | 49 points / 49 dots, fill `rgb(34, 197, 94)`, `pointer-events: none`, ratio 0.62 |
| Dot is a target | browser | press dot 20 → 49→50 at `dx 0, dy 0`, one POST, dots 50 |
| Undo | browser | one undo → 49 points, 49 dots |
| Dot 0.2 px from a vertex | browser | press dot 48 → 49→50 inserted, one POST |
| Vertex still grabbable | browser | 6 px from vertex 0 → moved 10 px, count 49→49 |
| Remove mode | browser | 0 dots, `edit-mode-remove`; Esc → 49 dots, `edit-mode-edit` |
