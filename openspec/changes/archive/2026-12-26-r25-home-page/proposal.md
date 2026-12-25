# A Tracefinity-like Home page: upload, auto-trace, library

## Why

The owner's verdict on the current UI: "I do not find the current iteration intuitive or
user friendly. I enjoyed tracefinity. I want as similar a user experience as we can achieve,
with a redefined UI and more 'automated' process, with less manual steps."

Today the page opens on a three-step wizard whose step 1 is an empty photo drop card and
whose library is a narrow left sidebar of name buttons. The photo has to be uploaded, then a
second click applies the sheet corners, then a third runs the trace — three decisions before
anything is seen. Tracefinity opens on a centered uploader with an illustration and a
tool library of cards, and a single-tracer setup runs scale and trace straight after the
upload. This change rebuilds **step 1 only** — the Home page — in that shape, with the
design system the later pages will reuse.

## What Changes

- **The Home step replaces the photo step.** `HomeStep.svelte` is the page when nothing has
  been uploaded: a centered uploader (illustration, drop zone, `Upload photo`), and the tool
  library as cards. `PhotoStep.svelte` and the old sidebar `ToolLibrary.svelte` are deleted;
  the "Add a tool by hand" form moves into `ToolForm.svelte` behind a button.
- **One drop runs the whole start of the flow.** `App.onfile` uploads the photo, and when
  the API answers detected corners and a sheet name it posts `/sheet` with those corners and
  then `/trace`, then opens the trace step on the traced result. A photo with no sheet lands
  on the trace step asking for corners (unchanged behaviour). The uploader shows the stages
  reading → sheet → scale → trace → done while this runs (`lib/home.ts::STAGES`).
- **The library is cards.** `ToolThumb.svelte` draws a tool's outline fitted to its bounding
  box; each card shows name + size / point count / thickness (`lib/home.ts::toolCardMeta`),
  with a name filter and a recent/A–Z sort. Choosing a card opens the bin step.
- **Design tokens.** `app.css` is rewritten to the dark palette the owner liked in the
  reference app (ink base `#0c0e12`, panel `#161a22`, glass edge, accent `#3b9ece`),
  exposed as custom properties; the existing components keep working because the old
  variable names (`--bg`, `--panel`, `--line`, `--text`, `--muted`, `--accent`, `--danger`)
  are kept.
- **The step bar is hidden on Home.** `flow.ts` renames step 1 from `photo` to `home`; the
  bar (and the sidebar tool list on the inner steps) appears only once a photo is in play.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `ui`: the Home step (uploader + auto-trace + card library), the step names, the tokens.

## Impact

- `ui/src/components/HomeStep.svelte`, `ToolThumb.svelte`, `ToolForm.svelte` (new);
  `PhotoStep.svelte`, `ToolLibrary.svelte` (deleted); `App.svelte`, `app.css`,
  `lib/flow.ts`, `lib/home.ts` (new); tests `lib/home.test.ts` (new), `lib/flow.test.ts`
  (updated); `nix/ui.nix` (ui-build greps, ui-tests PASS line).
- `openspec/specs/ui/spec.md` (the three-step requirement, plus three new ones).

## Out of scope

- The trace page and the bin page (each its own change; they keep their current components).
- Shadow foam.
- Auth, themes (light/dark), camera capture, projects, photo stations.
