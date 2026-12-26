# Tasks — r30-remove-by-hand-tool

- [x] 1.1 `ui/src/components/ToolForm.svelte` deleted; `HomeStep.svelte` loses the import, the
  `adding` state, the "Add a tool by hand" button and the `{#if adding}` block; `App.svelte`
  loses `oncreated` and the prop binding.
  prove: `grep -rnE 'add-by-hand|ToolForm|oncreated' ui/src` empty; `cd ui && pnpm check` clean, `pnpm test` passes.
- [x] 1.2 `nix/ui.nix`: the `grep -Fq "Add a tool by hand"` assertion removed from `checks.ui-build`.
  prove: `nix build .#checks.x86_64-linux.ui-build` passes.
- [x] 1.3 Docs: `docs/manual-testing.md` by-hand sentence removed and the seed note no longer
  names a create form; `ui/README.md`'s `samples.json` row names only the demo seed.
  prove: `grep -n 'by hand' docs/manual-testing.md ui/README.md` has no by-hand tool line.
- [x] 1.4 Spec delta: remove "A tool can be added by hand from the home page"; modify "The UI
  ships sample outlines and a seeded demo path" to drop the create-form clause.
  prove: `nix run .#openspec -- validate r30-remove-by-hand-tool --strict` → valid.
- [x] 1.5 Live check on the dev server: home page has no by-hand button, only "Upload photo".
  prove: browser DOM at 5173 — `add-by-hand` null, `add-tool-form` null, uploader actions `["Upload photo"]`; 84 vitest tests pass, svelte-check 0 errors.
- [x] 1.6 Gate: `nix fmt`; `nix flake check --keep-going`; commit; archive.
  prove: gate prints all checks passed; `ls openspec/changes` has only archive and m7a-scan-handoff.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The element is gone from source | grep of ui/src and nix for the six removed identifiers (`add-by-hand`, `add-tool-form`, `add-tool-submit`, `use-sample`, `sample-select`, `ToolForm`, `oncreated`) | no matches |
| UI tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 9 files, 84 passed |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| Home page live on 5173 | browser DOM after hot reload | `add-by-hand` null, `add-tool-form` null, uploader actions `["Upload photo"]` |
| Gate | `nix flake check --keep-going` | all checks passed! (ui-tests, ui-build, openspec-validate, backend-smoke, pre-commit, treefmt) |
| Archive | `nix run .#openspec -- validate --all --strict` | 13 passed, 0 failed |
