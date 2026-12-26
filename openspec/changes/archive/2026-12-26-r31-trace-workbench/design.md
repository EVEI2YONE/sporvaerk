# Design — r31-trace-workbench

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Native `<details>`/`<summary>` for the inspector sections | Hand-rolled disclosure state | Svelte 5 renders the `open` attribute reactively; keyboard toggle free; no extra state to test |
| 2 | Summary values derived from the API response only (`mm_per_px`, `traced.model`, `pickedOutline.points.length`, `width_mm`, `height_mm`), never recomputed | Recomputing size locally | "The UI holds no rule of its own" (ui spec); browser: collapsed Outline summary reads `49 pts · 95.2 × 137.7 mm` after a trace |
| 3 | `lib/flow.ts` deleted with `StepBar.svelte`; `App.svelte` keeps a plain `step` union | Keeping the unused state machine (dead code) | AGENTS.md "No dead code"; `grep -rn 'lib/flow' ui/src` empty; ui PASS literal updated |
| 4 | UI test count literal updated in `nix/ui.nix` (drop `stepStates, nextStep`) | Leaving the literal stale | `checks.ui-tests` prints a literal that names only tests that run |
| 5 | Bundle greps for `Scale & trace` / `Bin & 3D` removed in the same commit as the labels | Leaving the greps (ui-build would fail) | `nix build .#checks.x86_64-linux.ui-build` passes |
| 6 | One-line summary strings are pure helpers in `ui/src/lib/summary.ts`, vitest-tested, derived only from API answers | Inline expressions in the template (untestable here: vitest runs in node, no jsdom) | `summary.test.ts`: `scaleSummary(0.1, 'a4', 'sheet')` → `A4 · 0.1000 mm/px`; `outlineSummary(o(49), true)` → `49 pts · 95.2 × 137.7 mm` |
| 7 | The picked outline is handed to the bin view by a `Continue to bin` control in the inspector calling `oncontinue` (`step = 'bin'`) | A step-bar chip (removed); auto-advancing on trace (loses the calibration step) | browser: `to-bin` absent before a trace, present after; clicking it shows the bin create form |
| 8 | `BinStep` heading drops its step number (`Bin & 3D`) | Keeping "Step 3 ·" with no steps | `grep -c 'Step 3' ui/src/components/BinStep.svelte` → 0 |
