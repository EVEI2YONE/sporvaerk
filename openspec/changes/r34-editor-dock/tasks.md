# Tasks — r34-editor-dock

- [x] 1.1 `ui/src/components/Icon.svelte`: lucide-style 24-unit stroke icons (cursor, plus, minus, undo, redo, reset, help) in `currentColor`.
  prove: browser — each dock button carries one `<svg>`; `pnpm check` clean.
- [x] 1.2 `ui/src/lib/editorTools.ts` + `editorTools.test.ts`: `EDITOR_TOOL_GROUPS`, `EDITOR_TOOLS`, `chordLabel`, `ariaShortcut`, `iconOnly`, key badges taken from `POINT_SHORTCUTS`.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test'` → 11 files, 96 passed.
- [x] 1.3 `TraceStep.svelte`: old `.edit-bar` text row removed; `.editor-dock` (role toolbar, `editor-dock` test id) centred over the canvas while editing; buttons icon + label + `<kbd>`; `runTool` / `toolDisabled` / `toolActive`; `aria-pressed`, `aria-keyshortcuts`, `aria-expanded`; keys panel, hint, edit-error kept.
  prove: browser 1280×800 on 5173 after trace with `birefnet-v2-lite` — dock 568×35 one row, centre offset 0, key badges V/A/X/?, `Move` active.
- [x] 1.4 Spec delta: MODIFIED "The trace step offers an outline point editor" (dock, visible badges, all four scenario names kept) plus two scenarios; 500-char prose limit respected.
  prove: `nix run .#openspec -- validate r34-editor-dock --strict` → valid.
- [x] 1.5 Docs: `docs/manual-testing.md` §2.3 names the dock; `ui/docs/design.md` Shape lists `editorTools.ts` and `Icon.svelte`; `nix/ui.nix` PASS literal names the new helpers.
  prove: grep of the three files.
- [x] 1.6 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 11 files, 96 passed |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| Dock only while editing | browser: after trace before/after pressing Edit outline points | `editor-dock` absent, then present |
| One centred row | browser 1280×800 | dock 568 × 35, button tops = 1 distinct row, centre offset from pane centre 0, top gap 46 px |
| Icon + label + key badge | browser | buttons `Move V`, `Add point A`, `Remove point X`, `Undo`, `Redo`, `Reset`, `Keys ?`; Undo/Redo icon-only (`aria-label`), badges V/A/X/? |
| Active pill | browser | `Move` lit (`aria-pressed=true`), others off; pressing Add point lights it, `v` returns to Move |
| Keys panel + `?` | browser: `?` then Esc | 8 rows open, Keys lit and `aria-expanded=true`; Esc closes |
| No pan on dock press | browser: pointerdown on a dock button | `.stage` transform unchanged |
| No horizontal scrollbar | browser 1280×800 | `scrollWidth === clientWidth` |
| Earlier wrap fixed | first build vs final | 349 × 64 / 3 rows (left:50%) → 568 × 35 / 1 row (inset auto + max-content) |
| Gate | `nix flake check --keep-going` | all checks passed! |
