# Tasks — r31-trace-workbench

- [x] 1.1 `StepBar.svelte`, `lib/flow.ts`, `lib/flow.test.ts` deleted; `App.svelte` routes with a local `step` union, no step bar; header brand returns home; bin view offers a return to the trace when a photo is in play.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test && pnpm check'` passes; browser on 5173: no `[data-testid="stepbar"]`, no step-back/step-next.
- [x] 1.2 `TraceStep.svelte`: step heading removed; right column is an inspector of `<details>` sections Scale / Trace / Outline with resolved values in their summaries; `mm-per-px` testid kept.
  prove: browser after tracing `tests/fixtures/a4-tool.jpg`: Outline summary reads `N pts · W × H mm`, Scale summary shows sheet + mm/px or "not scaled yet"; document 1280×800 has no horizontal scroll.
- [x] 1.3 `nix/ui.nix`: drop `Scale & trace` and `Bin & 3D` bundle greps; update the ui PASS literal (drop `stepStates, nextStep`, add the summary helpers).
  prove: `nix build .#checks.x86_64-linux.ui-build` passes.
- [x] 1.4 Docs: `docs/manual-testing.md` no longer describes the step bar; `ui/docs/design.md` Shape block names the components that exist.
  prove: grep of both docs.
- [x] 1.5 Summary strings as pure helpers (`ui/src/lib/summary.ts`) with vitest tests; the inspector uses them.
  prove: `pnpm test` lists `src/lib/summary.test.ts` ok.
- [x] 1.6 The picked outline continues to the bin: `Continue to bin →` in the inspector (`oncontinue`), shown only while an outline is picked.
  prove: browser: `to-bin` absent before the trace, present after; clicking shows the bin view with the create form.
- [x] 1.7 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed; `nix run .#openspec -- validate --all --strict` → 13 passed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The wizard chrome is gone from source | grep of ui/src for StepBar, lib/flow, hasTool, canJump, stepStates | no matches |
| UI unit tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 9 files, 84 passed (summary.test.ts 6 tests included) |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| No wizard chrome on the trace view (live 5173) | browser after uploading `tests/fixtures/a4-tool.jpg` | stepbar null, step-back null, step-next null, "Step 2" absent, brand-home present |
| Unset summaries say so | browser before scaling | Scale `not scaled yet`, Trace `scale first`, Outline `no outline yet` |
| Inspector summaries carry resolved values | browser after Apply paper scale then trace | Scale `A4 · 0.1000 mm/px` (closed), Trace `birefnet-v2-lite · 4 candidates` (closed), Outline `49 pts · 95.2 × 137.7 mm` (open) |
| No horizontal scrollbar at 1280×800 | browser | scrollWidth 1265 === clientWidth 1265 before and after the trace |
| The picked outline continues to the bin | browser: click `to-bin` after the trace | bin view shown: heading `Bin & 3D`, `tool-name` create form present, `back-trace` present, stepbar absent |
| The bin view returns to the trace | browser: click `back-trace` | canvas (`corrected-wrap`) shown again |
| The brand returns home | browser: click `brand-home` | home uploader shown (`Drop a photo of your tools`), no stepbar |
| Docs updated | grep 'three-step flow' in docs/manual-testing.md, 'ToolLibrary' in ui/docs/design.md, 'Step 3' in BinStep.svelte | 0, 0, 0 |
