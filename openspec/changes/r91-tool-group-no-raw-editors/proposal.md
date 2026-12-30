# r91-tool-group-no-raw-editors: the Tool group stops asking for raw data

## Why

The drawer's Tool group exposed two raw data forms: a textarea of thickness stations
("u thickness" per line) with a depth-step field and a Save profile button, and a collapsed
"Edit the outline points" section taking the outline as JSON or "x y" lines. The owner does
not understand them and nobody will hand-edit outline points or station tables — a traced
outline and a measured profile are not typed in by hand.

## What Changes

- `ui/src/components/BinStep.svelte`: the stations textarea, the depth-step field, the Save
  profile button, the pocket-depths line and the whole "Edit the outline points" section are
  removed; the Thickness profile heading now carries one read-only line
  (`profile-note`); `saveOutline`, `saveProfile` and their state go with them.
- `ui/src/lib/drawer.ts`: `profileSummary(stations, stepMm)` — the read-only line.
- Specs: MODIFIED `ui` "The bin view's parameters live in a collapsible drawer" (no textarea
  of raw points, stations or a depth step).
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The API: `POST /api/tools/{id}/thickness-profile` and `POST /api/tools/{id}/outline` stay.
- A proper profile editor (a graph or a couple of numbers) — if wanted later.
