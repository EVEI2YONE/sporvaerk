# Design — r44-one-edit-mode

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | One default mode `edit`: `pressTarget(points, at, 16 px, 10 px)` decides vertex → edge → nothing | keeping Move and Add (the friction the user reported); a modifier key for insert (undiscoverable) | browser: dock shows Edit pressed by default; drag a vertex → moved; press the ring → inserted at the closest edge point |
| 2 | Vertex reach (16 px) always beats an edge nearer than it | edge-first on distance to the ring (a dense 138-point ring would insert a neighbour when you meant to grab) | `edit.test.ts` pressTarget: a press 1.5 px from vertex 0 on the bottom edge is `{kind:'vertex', index:0}` |
| 3 | Edge reach 10 CSS px, converted to mm with `imageLength` | 20 px reach (a press inside the pocket would insert on the far wall); a fixed mm reach (unusable at 422 % zoom) | browser at 132 %: inserts at 6–8 px and 7.6 px, none at 12.2, 13.4, 14.6 px; far press 446 px → pan, no insert |
| 4 | An edge press inserts and **drags** the new point in the same gesture, committing once on release | insert-only on click, then a separate drag (two history entries, two saves, and the point is in the wrong place) | browser: 49 → 50 points, new point at midpoint + 18 px (where it was dragged), **one** POST `/api/traces/42/outline`, one undo returns 49 |
| 5 | Remove stays a separate armed mode (`X`); Esc returns to Edit | folding delete into Edit (Delete key exists for the selected point; a plain press deleting a vertex is unrecoverable surprise) | browser: `X` → Remove point pressed, vertex class `edit-point remove`, hint "click a point to remove it"; Esc → Edit pressed |
| 6 | Midpoint dots removed with `midpoints()`, `.edit-point.midpoint`, `.edit-point.add` and `--node-create` | keeping them (138 dots = the clutter; two insertion metaphors) | grep: no `midpoint` in `ui/src`, `nix/ui.nix` PASS literal names `pressTarget` instead of `midpoints`; browser `[data-testid^=outline-midpoint-]` count 0 |
| 7 | `V` and `A` both map to `edit` | `A` = insert-only mode (keeps the mode the user asked to remove) | `shortcuts.test.ts`: `matchPointShortcut('v'|'V'|'a') === 'edit'`; browser: after `A` and after `V`, `edit-mode-edit` is pressed |
| 8 | A press away from the ring still pans (no `panMoved` click guard needed — the old Add-mode click effect is deleted) | keeping the separate click handler (two handlers for one press) | browser: after zoom, press 446 px from the ring → stage transform changed, count unchanged, no POST |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test` before the impl | 5 × `pressTarget is not a function`; editorTools expected `['move','add','remove']` to equal `['edit','remove']`; shortcut expected `'move'` to be `'edit'` |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **158 passed**; svelte-check 0 errors 0 warnings |
| Dock | browser | six buttons; `edit-mode-edit` `aria-pressed=true`; no `edit-mode-move`/`edit-mode-add` in the DOM |
| Vertex drag | browser | vertex 0 moved (30, 6) px, vertex 1 unchanged, one `POST /api/traces/42/outline`, Undo enabled |
| Press near, not on, a vertex | browser | 6 px along the ring from vertex 0 → vertex moved (10, 4) px, count 49 → 49, one POST |
| Edge insert + drag | browser | 49 → 50, new point 18.1, 18 px past the edge midpoint, one POST, hint `saved` |
| Undo | browser | one Undo → 49 points |
| Remove mode | browser | `X` arms Remove (`aria-pressed`), handle class `edit-point remove`, hint "click a point to remove it" |
| Esc / A / V | browser | Esc → `edit-mode-edit`; `A` → `edit-mode-edit`; `V` → `edit-mode-edit` |
| Shortcut list | browser | `?` opens; row reads `V or A  Edit  Drag a point to move it; press the outline to add a point there`; Esc closes |
| Pan | browser | press 446 px from the ring → stage `translate` changed, count 50 → 50, no POST |
| Reach bands at 132 % | browser | inserted at 7.6 / 6.4 / 7.2 px; not at 12.2 / 13.4 / 14.6 px |
