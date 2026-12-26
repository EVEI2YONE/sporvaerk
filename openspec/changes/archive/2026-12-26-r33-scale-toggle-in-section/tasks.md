# Tasks — r33-scale-toggle-in-section

- [x] 1.1 `TraceStep.svelte`: view control moved from the toolbar to the Scale `<summary>` row with a guarded click; post-trace `.modes` not rendered; `.zoom` keeps the right edge (`margin-left: auto`); `.view-toggle`/`.sec-toggle` styles replaced by `.sec-action`.
  prove: browser 1280×800 on 5173 after tracing `tests/fixtures/a4-tool.jpg` — `.modes` absent, toolbar buttons `["−", "+", "Fit"]`, toggle inside `details.sec > summary`, zoom offset from pane right 0 px; `cd ui && pnpm test` 90 passed, `pnpm check` clean.
- [x] 1.2 Spec delta: MODIFIED "A trace's result is shown in the editor pane" — the control lives in the Scale summary, not the canvas toolbar; all four existing scenario names kept verbatim; one scenario added (zoom-only toolbar); prose under 500 chars.
  prove: `nix run .#openspec -- validate r33-scale-toggle-in-section --strict` → valid.
- [x] 1.3 Docs: `docs/manual-testing.md` §2.3 names the Scale summary control and the zoom-only toolbar.
  prove: grep of the file.
- [x] 1.4 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 10 files, 90 passed |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| Pre-scale toolbar unchanged | browser after upload | `.modes` buttons `["Paper corners", "Caliper measure"]`, no `scale-view-toggle` before a trace |
| Post-trace toolbar is zoom only | browser after Apply paper scale → trace | `.modes` absent, `.toolbar` buttons `["−", "+", "Fit"]`, zoom cluster flush right (offset 0 px) |
| Toggle lives in the Scale summary | browser post-trace | `scale-view-toggle` is inside `details.sec > summary`, inside `.controls`, not `.pane`; label "Adjust the scale"; details closed (`open=false`) while the toggle is visible |
| Guard: the click does not toggle the section | browser: capture listener on the toggle, then click | `defaultPrevented=true`, `photo-wrap` shown, details `open=true`, label "← Back to the traced result" |
| Round trip | browser: click again | `corrected-wrap` shown, label "Adjust the scale", details closed again; summary text click still toggles the details on its own |
| No horizontal scrollbar | browser 1280×800 | `scrollWidth 1265 === clientWidth 1265` |
| No stale classes | `grep -n 'view-toggle\|sec-toggle' ui/src/components/TraceStep.svelte` | no markup hits (test id `scale-view-toggle` unchanged) |
