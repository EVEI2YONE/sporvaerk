# Design — r79-bin-plane-pill

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Four generic parts: `Pill` (the floating centred container), `PillButton` (icon, label, key badge, pressed state), `PillField` (label + control), `Kbd` (key badge). No bin state in them; they read app.css tokens and take a `class` | one `BinPlanePill` monolith (nothing to reuse) | the four files import no bin state; a second view can render `Pill` inside its own relative container |
| 2 | `PillButton` reuses `Icon`, `chordLabel`/`ariaShortcut` from `editorTools.ts` | a second chord formatter | one formatter for both docks |
| 3 | The pill lives in `.pane-2d` (already `position: relative`), beside `.fill`, not inside `LayoutPlane` | inside the SVG (a foreignObject) | browser: the pill is centred over the plane, above the drawing |
| 4 | The plane's keys live in `binShortcuts.ts` and drive the handler, the hints and the `?` list | inline key checks (hints drift) | unit test: every advertised chord fires its own id |
| 5 | Select is the plane's one mode: pressed, and clicking it or pressing V keeps it | a fake mode toggle | browser: `pill-select` is `aria-pressed=true`; V leaves it pressed |
| 6 | Snap is a pill field (label + `select`, same `snap-step` testid); G turns snap off and back to the last step it held | a toggle button plus a number field | browser: G toggles Off <-> last step |
| 7 | Recenter runs the same fit as the drawer's Fit grid button (which stays in the drawer, as the owner asked) | a zoom/pan reset (the plane has no zoom) | browser: Recenter posts `/api/bins/layout` with the fit mode |
| 8 | **+ Add channel** leaves the drawer; the channel rows and Clear channels stay | duplicating the button in both places | browser: no `add-channel` in the drawer; `pill-channel` adds a row |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | Snap select and + Add channel in the Board group; no pill |
| After | browser | see tasks.md |
