# Design — r52-bin-drawer

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The drawer is a `BinStep`-owned `<aside>` in the bin view's own 2-column grid (300 px + workspace), not the App's tool-list aside | restyling the App's `aside.library` list into a settings panel (it is the tool switcher; the drawer is bin parameters and the two are different lists); a fixed overlay drawer that covers the panes | browser: the drawer's box is left of the 2D pane, `drawer-toggle` collapses it to 40 px and the panes take the freed width |
| 2 | Collapse is a boolean on the component (`drawerOpen`), the rail keeps only the toggle and the `▶` label; nothing is persisted | localStorage (a bin view that opens collapsed on reload hides the parameters the owner asked to see; the owner said hide when not relevant, not remember) | browser: toggle collapses to 40 px, collapses leaves 0 inputs in the DOM, toggle again restores them |
| 3 | Groups are native `<details class="sec">` (Dimensions, Cutout, Base, Board, Tool) with the resolved value in a `sec-val` span in the summary row | a custom accordion component (more state); tabs (the owner said dropdowns or something to hide them); a single flat list (the old bug: everything at once) | browser: each `sec-*` opens/closes; collapsed Cutout summary reads `20 mm deep · clearance 1 mm · no chamfer` |
| 4 | Dimensions, Cutout and Base are open by default; Board and Tool are closed | all closed (the primary parameters hidden); all open (the wall of fields again) | browser: on open `sec-dimensions/cutout/base` are `open`, `sec-board/tool` are not |
| 5 | Clearance is exposed as a millimetre field **plus** the four named chips (Snug 0.5, Standard 1.0, Loose 2.0, Roomy 3.0) from the legacy app, active chip marked `aria-pressed` within 0.05 mm | a slider (the legacy app's control, but a bare number carries no meaning); chips only (no in-between value) | vitest `activeClearancePreset`; browser: click Loose writes 2 and the summary follows; Generate bin posts `"clearance":2` |
| 6 | The thickness profile form (stations, depth step, Save profile, pocket depths) and the outline editor move into the drawer's **Tool** group; `ToolDetail.svelte` is deleted | keeping `ToolDetail` as a card below the panes (the owner's complaint: parameters scattered down the page) | browser: `sec-tool` opens → stations textarea, step, Save profile → `Pocket depths: 33.0 / 23.0 mm`; `sec-outline` nested inside |
| 7 | The tool list moves from the App's aside into the drawer's **Tools** group; `onselect` reuses `App.selectTool` | leaving the aside beside the drawer (two left columns; the owner asked for a sidebar holding the parameters) | browser: clicking `Wera 26 RA-R` in the drawer switches the bin view, the active row and the `tool-line` follow |
| 8 | The mesh stats line and the Download STL link sit in the workspace header above the panes, not in the drawer | in the drawer footer (they are a result of Generate, not a parameter; the workspace header is beside the 3D view they describe) | browser: `bin-info` and `download-stl` are above the split, inside `.ws-head` |
| 9 | The drawer is `position: sticky` with `min-height: calc(100vh - 100px)` and its own scroll in `.drawer-body`, keep `Generate bin` in a fixed footer | a page-width drawer that scrolls with the document (the primary button scrolls away) | browser: at 1500×1000 the drawer spans the viewport height and Generate bin is visible while the body scrolls |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (UI) | `pnpm --dir ui test -- drawer` before the helper | see tasks |
| Gate | `nix flake check --keep-going` | see tasks |
