# r97-tool-margin-name: the padding is called the tool margin in the UI

## Why

The bin's outer margin bounds everything at the wall. The parameter that bounds every tool was
still called **Padding** in the drawer, so two parameters that do the same job for the same
reason carried unrelated names. The owner asked for the rename to match the outer margin.

## What Changes

- `ui/src/lib/drawer.ts`: `PARAM_HINTS.tool_margin` (was `padding`) with the shared-band
  wording; `cutoutSummary` reads `tool margin N mm`; `dimensionsSummary` reads
  `outer margin N mm` so the two margins are told apart.
- `ui/src/components/BinStep.svelte`: the Cutout slider is labelled **Tool margin**
  (`id` and `data-testid` `tool-margin`), bound to the same `padding` field.
- Specs: MODIFIED `ui` — the Cutout slider requirement is now the tool margin.
- Docs: `docs/manual-testing.md`.

## Out of scope

- The API and store field stays `padding` (a rename there is a store migration and ~200
  references across code and specs).
- The rest of the parametric names were reviewed and kept; see design.md.
