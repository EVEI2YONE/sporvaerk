# Tasks — r32-outline-actions

- [x] 1.1 `ui/src/lib/outlineActions.ts` + `outlineActions.test.ts`: `outlineActionRow`, `showCandidatePicker`, `scaleViewLabel`.
  prove: `cd ui && pnpm test` lists `src/lib/outlineActions.test.ts` ok.
- [x] 1.2 `TraceStep.svelte`: toolbar tab pair replaced by one view control (`scale-view-toggle`: "Adjust the scale" ↔ "← Back to the traced result"); no button labelled "Traced result"; switching to the scale view opens the Scale section; the point editor leaves the toolbar and the view toggle exits it first.
  prove: browser on 5173 — after a trace `.modes` holds one button "Adjust the scale"; no button reads exactly "Traced result"; after pressing it `photo-wrap` shows, label flips, Scale details `open`.
- [x] 1.3 `TraceStep.svelte`: inspector action row (`outline-actions`) with `cta-secondary` "Edit outline points" and `cta-primary` "Continue to bin →"; while editing "Done" + "Save outline" (disabled until dirty); Continue is not offered with unsaved edits; the contextual edit bar keeps Move/Add/Remove/Undo/Redo/Reset/Keys only.
  prove: browser — row = ["Edit outline points", "Continue to bin →"], `to-bin` background `rgb(59, 158, 206)`; entering the editor gives ["Done", "Save outline (disabled)"], no `to-bin`, 49 point handles, no save button in the edit bar.
- [x] 1.4 Candidate picker only when `traced.outlines.length > 1`, picked row neutral (`--elevated` fill, ✓, no accent border, `aria-pressed`).
  prove: browser — with 4 candidates the picker shows 4 rows and the picked border is `rgb(42, 51, 68)`; with 1 candidate no picker and no "Pick the tool outline" label.
- [x] 1.5 Spec delta: four requirements modified (overlay/picker, editor pane/view control, zoom wording, point editor row) plus the continue-to-bin requirement's unsaved-edits clause.
  prove: `nix run .#openspec -- validate r32-outline-actions --strict` → valid.
- [x] 1.6 Docs: `docs/manual-testing.md` §2 names the view control, the picker-only-with-choice rule and the action row; `ui/docs/design.md` Shape lists `lib/outlineActions.ts`.
  prove: grep of both docs.
- [x] 1.7 `nix/ui.nix`: PASS literal names the three new helpers.
  prove: `grep -o 'PASS vitest:[^"]*' nix/ui.nix` includes them.
- [x] 1.8 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed; `nix run .#openspec -- validate --all --strict` → 14 passed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Helper rules | `nix develop -c bash -lc 'cd ui && pnpm test'` | 10 files, 90 passed (`outlineActions.test.ts` 8) |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| No "Traced result" button; one view control | browser 1280×800 on 5173 after trace | `.modes` buttons = ["Adjust the scale"], `tracedResult=false` |
| View control round trip | browser: press `scale-view-toggle`, then again | photo-wrap shown, label "← Back to the traced result", Scale details open, edit bar gone, row back to ["Edit outline points", "Continue to bin →"]; pressing again returns `corrected-wrap` and label "Adjust the scale" |
| Action row in the inspector, both CTAs emphasised | browser | row buttons ["Edit outline points", "Continue to bin →"]; toggle in `.controls` not `.pane`; Continue background `rgb(59, 158, 206)`; edit button class `cta-secondary` |
| Editing swaps the row | browser: press Edit outline points | row ["Done", "Save outline (disabled)"], `to-bin` absent, 49 handles, edit bar = Move/Add point/Remove point/Undo/Redo/Reset/Keys ?, no `edit-save` inside the edit bar |
| Four candidates | browser after tracing with `birefnet-v2-lite` | 4 `candidate-N` rows, picked border `rgb(42, 51, 68)` (not accent) |
| One candidate | browser after tracing with `birefnet-v2` | status `birefnet-v2 · 1 candidate · 14.8 s`, picker label list empty, 0 `candidate-N` nodes, summary `49 pts · 95.2 × 137.7 mm` |
| No horizontal scrollbar | browser 1280×800 | `scrollWidth 1265 === clientWidth 1265` |
| Gate | `nix flake check --keep-going` | all checks passed! |
