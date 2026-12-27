# Tasks — r46-cursor-per-action

- [x] 1.1 Red: `editCursor` tests in `edit.test.ts` (vertex / midpoint / edge / away / dragging / Remove).
  prove: `pnpm test -- edit` → 4 × `(0 , editCursor) is not a function`; 163 old tests pass.
- [x] 1.2 `ui/src/lib/edit.ts`: `editCursor(target, mode, dragging)` — `grabbing` while a drag runs; `vertex` → `grab` (Edit) / `pointer` (Remove); dot or edge → `copy` (Edit) / `default` (Remove); away → `default`.
  prove: `pnpm test` → 14 files, **167 passed**; `pnpm check` → 0 errors 0 warnings.
- [x] 1.3 `TraceStep.svelte`: `hoverTarget` state; one `pointermove`/`pointerleave` effect on the wrap calling `pressTargetAt` (the same hit test a press runs); `cursor = editCursor(hoverTarget, editMode, dragPoints !== null || panning)`; wrap `style="…; cursor: {cursor}"`; `.edit-point { cursor: inherit }` so the wrap's cursor reaches the vertex circles.
  prove: tests + browser below.
- [x] 1.4 Browser proof (5173, `tests/fixtures/a4-tool.jpg`, 49-point ring): vertex → `grab` (circle's own computed cursor `grab`); midpoint dot → `copy`; 25 % along a 318 px edge → `copy`; empty canvas 366.9 px from the ring → `default`; mid-drag `grabbing`, after release `default`; Remove: vertex `pointer`, long-edge point `default`, 0 dots, Esc → `copy` and 49 dots back; `pointerleave` → `default`, re-enter a vertex → `grab`; 49 points before and after every probe.
  prove: browser transcripts this turn.
- [x] 1.5 Docs + nix: `docs/manual-testing.md` cursor sentence, `ui/docs/design.md` `edit.ts` line, `nix/ui.nix` PASS literal adds `editCursor`.
  prove: grep of all three.
- [x] 1.6 Change `r46-cursor-per-action` (ui: one ADDED requirement, prose under 500 chars), validate, gate, commit named files, archive, `validate --all --strict`, rebuild `ui/dist`, restart 8787, served bundle carries the cursor rule.
  prove: `openspec validate --strict` → valid; `nix flake check --keep-going` → all checks passed!; bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 167 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Vertex | browser | wrap `grab`, circle `grab` |
| Midpoint dot | browser | `copy` |
| Ring between vertices | browser | `copy` |
| Empty canvas | browser | `default` (366.9 px from the ring) |
| Mid-drag / release | browser | `grabbing` during the drag, `default` after release |
| Remove mode | browser | vertex `pointer`, edge `default`; Esc → `copy` |
| Leave / re-enter | browser | `default` after `pointerleave`, `grab` on re-entering a vertex |
