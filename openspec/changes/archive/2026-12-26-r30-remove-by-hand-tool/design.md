# Design — r30-remove-by-hand-tool

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Delete the element outright (component, button, section, handler, prop, bundle assertion) | Hide it behind a flag; leave the button disabled | `grep -rn 'add-by-hand\|ToolForm\|oncreated' ui/src nix/ui.nix` is empty; the home page's only uploader action is "Upload photo" |
| 2 | `oncreated` goes with it, both sides (prop on `HomeStep`, handler in `App.svelte`); `upsert` stays because the trace path and `ToolDetail` still call it | Keep the prop wired to nothing (dead prop, svelte-check noise) | `svelte-check` clean; `grep -n oncreated ui/src/App.svelte ui/src/components/HomeStep.svelte` empty |
| 3 | `samples.json` stays as data; only the picker goes | Delete it with the form | `nix/ui.nix`'s `demo-seed` app reads `ui/src/lib/samples.json`; `nix run .#demo-seed` still seeds 3 tools |
| 4 | `BinStep.svelte`'s `data-testid="tool-name"` / `"tool-thickness"` inputs are untouched — same ids, different feature (create tool from the traced outline) | Rename them to avoid the collision | `grep -n 'tool-name' ui/src/components/BinStep.svelte` still finds the bin step's form |
