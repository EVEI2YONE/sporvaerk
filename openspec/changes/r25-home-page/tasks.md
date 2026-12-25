# Tasks — r25-home-page

- [x] 1.1 `ui/src/lib/home.ts` (new): the stage machine (`STAGES`, `stageIndex`), `uploadPath`
  (corners only when the detector found a sheet, and only with a `paper`), `traceSummary`,
  `sizeLabel`, `toolCardMeta`, `whenLabel`, `filterTools`; `home.test.ts` with 10 cases.
  prove: `nix develop -c pnpm test` in `ui/`.
- [x] 1.2 `ui/src/lib/flow.ts` (changed): step 1 is `home` ("Home"); `stepHint`, `canJump`,
  `prevStep`, `stepStates` follow; `flow.test.ts` rewritten (7 cases).
  prove: `nix develop -c pnpm test` in `ui/`.
- [x] 1.3 `ui/src/app.css` (rewritten): dark palette, radii and type scale as custom
  properties (`--bg #0c0e12`, `--panel #161a22`, `--accent #3b9ece`, …), the old variable
  names kept so the trace and bin steps render unchanged; global button/input styling.
  prove: `grep -F -- "--accent: #3b9ece" ui/dist/assets/*.css` after `pnpm build`.
- [x] 1.4 `ui/src/components/HomeStep.svelte` (new): the uploader (illustration, drop zone,
  tips, `Upload photo` + `Add a tool by hand`, stage strip, error) and the card library
  (count, name filter, recent/A–Z sort, the outline thumbnail per card). `PhotoStep.svelte`
  and `ToolLibrary.svelte` removed.
  prove: the browser check — empty state, 0 cards, `drop: true`, no step bar.
- [x] 1.5 `ui/src/components/ToolThumb.svelte` and `ToolForm.svelte` (new): the outline
  drawn in its own bounding box plus 10 % pad; the by-hand form (name, thickness, sample
  outline) calling `createTool`.
  prove: browser check — a stored tool's card draws its outline; by-hand add errors on an
  empty name and creates a tool with a sample outline.
- [x] 1.6 `ui/src/App.svelte`: Home is the page when nothing is uploaded; `onfile` now runs
  upload → `/sheet` with the detected corners → `/trace` with no click, and only a photo
  with no sheet stops on the trace step; the trace step is full width (no sidebar); the bin
  step keeps the tool list; a stored tool opened from a card builds its bin on its own.
  prove: the browser check against the built SPA at `--port 8797` — the pliers photo lands on
  the traced result, 166 pts 56.6 × 198.2 mm; Next → create → the 3D bin 402624.7 mm³,
  12140 triangles, 2×5 grid; a stored tool card opens a built bin in 0.5 s.
- [x] 1.7 `ui/src/components/TraceStep.svelte`: the `uploaded` effect keeps `view = 'result'`
  when the auto path traced before the step mounted (it reset the view to `photo`, so the
  result of the auto path was hidden behind the scale overlay).
  prove: the result view shows the mask overlay and the ring after the auto path.
- [x] 1.8 `nix/ui.nix`: the ui-build check greps the Home strings and the token; the
  ui-tests PASS line lists the new helpers.
  prove: `nix build .#checks.x86_64-linux.ui-build .#checks.x86_64-linux.ui-tests`.
- [x] 1.9 Gate: `nix flake check --keep-going`, then commit and archive.
  prove: `nix flake check --keep-going` → "all checks passed!".
