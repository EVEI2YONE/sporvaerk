# Remove the "Add a tool by hand" form from the home page

## Why

The owner asked for the by-hand tool element to come off the UI entirely until a hand-drawn
outline can replace it. As built (`ToolForm.svelte`), the form never produced a usable tool:
submitting it without the sample checkbox posts `outline: []`, and `POST
/api/tools/{id}/bin` then answers `409 tool N has no outline to build a bin from`; ticking
"use a sample outline" stores one of the three `legacy-*` fixture outlines under whatever
name was typed, so the shape has nothing to do with the tool it is named after.

## What Changes

- Delete `ui/src/components/ToolForm.svelte` and its wiring in `HomeStep.svelte` (the
  `ToolForm` import, the `adding` state, the "Add a tool by hand" button, the `{#if adding}`
  block) and the now-unused `oncreated` prop and handler in `App.svelte`.
- Drop the `grep -Fq "Add a tool by hand"` bundle assertion from `checks.ui-build` (`nix/ui.nix`).
- Docs stop naming the removed element: `docs/manual-testing.md` no longer says to make a
  tool by hand in the UI; `ui/README.md` no longer calls `samples.json` the sample picker's
  source (it is the demo seed's only consumer).

## Out of scope

- A hand-drawn / typed outline source. Deferred by the owner; the prototype record
  (`sporvaerk-trace-prototype.html`, draw state) holds the design and no code lands here.
- `ui/src/lib/samples.json` is kept: `nix/ui.nix`'s `demo-seed` reads it.
- `ui/docs/design.md`'s shape block still names `ToolLibrary.svelte`, which was retired
  earlier; that stale prose is left alone.
