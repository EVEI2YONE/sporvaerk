# Tasks — r47-back-navigation

- [x] 1.1 Red: `ui/src/lib/nav.test.ts` — `pushTrail` (records the view left, no-op on the same view, home clears the trail, no mutation), `backFrom`, `backLabel`, `stopLabel`, `viewStops`, `backTargetFor` — failed with `Cannot find module './nav'`.
  prove: `pnpm test -- nav` → cannot find module; 167 old tests passed.
- [x] 1.2 `ui/src/lib/nav.ts` — pure navigation rules (trail as `View[]`, home is the root).
  prove: `pnpm test` → **15 files / 182 passed**; `pnpm check` → 0 errors 0 warnings.
- [x] 1.3 `ui/src/App.svelte` — `trail` state, `navigate(to)` (single site for every view change), `goBack()`, `goHome()` keeps the photo; header gains the one `← Back` (`nav-back`, `backLabel(backTo)`) and the `Home · Trace · Bin` stops (`nav-stop-*`, current `aria-current="page"`); `{#if step === 'home'}` no longer depends on `uploaded`; the aside's old `Home` / `← Back to trace` buttons removed.
  prove: browser below.
- [x] 1.4 `ui/src/components/HomeStep.svelte` — `hasTrace` + `onresume` props; `← Return to the trace in play` (`resume-trace`) in its own bar.
  prove: browser below.
- [x] 1.5 Browser proof (5173, fixture `tests/fixtures/a4-tool.jpg`): home has no nav chrome; after upload `← Back to home` + stops `Home · Trace*`; after Generate bin `← Back to the trace` + `Home · Trace · Bin*`, aside old buttons gone; Back bin → trace keeps **49 points** and the dock; Back trace → home, photo kept and `resume-trace` offered; resume → 49 points; brand → home with return offered (no longer destructive); library-opened bin → `← Back to home` → home; Bin stop jumps from trace.
  prove: browser transcripts this turn.
- [x] 1.6 Docs + nix: `docs/manual-testing.md`, `ui/docs/design.md` (`App.svelte` + `lib/nav.ts` lines), `docs/ui-navigation-and-options.md` marked item 1 built, `nix/ui.nix` PASS literal adds the six nav names and a `nav-back` bundle grep.
  prove: grep of all four.
- [x] 1.7 Change `r47-back-navigation`: MODIFIED "The trace view is one workbench page" and "The pages around the workbench stay reachable without the step bar" (all scenario names kept), ADDED "Every view offers a way back" and "Navigation keeps the trace in play"; prose measured under 500 chars.
  prove: `openspec validate r47-back-navigation --strict` → valid.
- [x] 1.8 `nix fmt`, stage by name, `nix flake check --keep-going`, commit, archive, `validate --all --strict` → 13 passed, rebuild `ui/dist`, restart 8787, bundle carries `nav-back`.
  prove: gate `all checks passed!`; bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 15 files, 182 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Home chrome | browser | `nav-back: false`, stops `false`, resume `false` |
| Trace | browser | `← Back to home`, stops `Home`, `Trace*` |
| Bin | browser | `← Back to the trace`, stops `Home · Trace · Bin*`, old aside buttons `false` |
| Back bin → trace | browser | 49 points, dock present, `← Back to home` |
| Back trace → home | browser | home, `← Return to the trace in play`, no nav |
| Resume | browser | 49 points, dock present |
| Brand keeps the trace | browser | home, `resume-trace` present |
| Library bin | browser | `← Back to home` → home |
| Stops jump | browser | `nav-stop-bin` BUTTON → bin (`Bin*`); `nav-stop-home` → home |
