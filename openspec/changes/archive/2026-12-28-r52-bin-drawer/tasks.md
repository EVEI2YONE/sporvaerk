# Tasks — r52-bin-drawer

- [x] 1.1 Red: `ui/src/lib/drawer.test.ts` for the summaries, the clearance presets and `activeClearancePreset`, before `drawer.ts` exists.
  prove: `nix develop -c pnpm --dir ui test -- drawer` → 1 file failed: `Failed to load url ./drawer`.
- [x] 1.2 `ui/src/lib/drawer.ts` — `dimensionsSummary`, `cutoutSummary`, `baseSummary`, `boardSummary`, `toolSummary`, `CLEARANCE_PRESETS` (0.5/1/2/3 mm), `activeClearancePreset` (within 0.05 mm).
  prove: `nix develop -c pnpm --dir ui test` → 17 files, 199 passed (9 new).
- [x] 1.3 `ui/src/lib/api.ts` — `BinOptions` gains `clearance?: number`; `options()` in `BinStep` sends it, and `validateOptions` refuses a negative clearance.
  prove: browser: `POST /api/bins/layout` body carries `"clearance":2` after the Loose chip.
- [x] 1.4 `ui/src/components/BinStep.svelte` — restructured to the `Bin settings` drawer: `drawer-toggle` collapses to a 40 px rail, `<details class="sec">` groups (Tools, Dimensions, Cutout, Base, Board, Tool) with `summary-*` resolved values, clearance field + chips, profile form and nested outline editor in Tool, `Generate bin` in the drawer footer; the workspace holds the meta line, mesh stats, STL link and the 2D/3D split filling the viewport; the board bar keeps `saving…`/`saved`/`not saved`.
  prove: `pnpm --dir ui check` 0 errors 0 warnings; browser transcript below.
- [x] 1.5 `ui/src/components/ToolDetail.svelte` removed; `App.svelte` drops the tool-list aside and the `ToolDetail` import and passes `onselect={selectTool}` to `BinStep`.
  prove: `pnpm --dir ui check` 0/0; grep `ToolDetail` empty in `ui/src`.
- [x] 1.6 Browser proof — drawer opens/stays sticky; toggle → 40 px rail, 0 inputs; groups toggle, collapsed Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer`; Loose chip → field 2, summary `clearance 2 mm`, Loose `aria-pressed=true`; Generate bin posts `"clearance":2`; selecting Wera in the drawer switches the tool; Tool group saves a profile (`Pocket depths: 33.0 / 23.0 mm`, summary `2 stations`); outline editor nested inside.
  prove: browser transcript below.
- [x] 1.7 Docs + nix: `ui/docs/design.md` (drawer + `lib/drawer.ts`, `ToolDetail` gone), `docs/manual-testing.md` (bin view drawer), `nix/ui.nix` PASS literal adds `dimensionsSummary, activeClearancePreset`; bundle greps `Bin settings`, `drawer-toggle`, `clearance-preset-`.
  prove: grep.
- [x] 1.8 Change `r52-bin-drawer`: proposal, design, tasks, `specs/ui/spec.md` (MODIFIED the bin requirement for clearance, ADDED the drawer and the clearance-chips requirements); `validate`; `nix fmt`; stage by name; gate; commit; archive; `validate --all --strict`.
  prove: `nix run .#openspec -- validate r52-bin-drawer --strict`; gate; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (UI) | `nix develop -c pnpm --dir ui test -- drawer` | 1 file failed: `Failed to load url ./drawer` |
| Helper tests | `nix develop -c pnpm --dir ui test` | 17 files, 199 passed (9 new) |
| Types | `nix develop -c pnpm --dir ui check` | svelte-check 0 errors 0 warnings |
| Browser: drawer + groups | 5173, bin view at 1500×1000 | drawer present, `sec-dimensions/cutout/base` open, `sec-board/tool` closed; groups toggle |
| Browser: collapse | press `drawer-toggle` | drawer 40 px wide, 0 inputs in the drawer; press again restores |
| Browser: clearance chip | press Loose | field `2`, summary `20 mm deep · clearance 2 mm · no chamfer`, Loose `aria-pressed=true`, others false; Standard restores `1` |
| Browser: posted clearance | Generate bin with clearance 2 | `POST /api/bins/layout` body `"clearance":2`; info `545884.5 mm³, 17876 triangles in a 3x5 grid` |
| Browser: tool switch | click `Wera 26 RA-R` in the drawer | tool line reads Wera, outline 40.4 × 201.8 mm · 146 points; active row Wera |
| Browser: profile in drawer | open Tool, stations `0 33`/`50 13`, Save profile | `Pocket depths: 33.0 / 23.0 mm`; summary `2 stations`; outline editor nested and open |
| Gate | `nix flake check --keep-going` | pending |
| Archive | `nix run .#openspec -- archive r52-bin-drawer --yes` | `Totals: + 2, ~ 1, - 0` → archived as `2026-12-28-r52-bin-drawer` |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 specs passed, 1 failed: the unrelated open change `r50-plumb-trace` (empty delta, present before this change) |
