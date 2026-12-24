# Tasks — r12-ui-loop

- [x] 1.1 `store.set_outline`, `POST /api/tools/{id}/outline` (409 for 1–2 points, `[]`
  clears) + 2 tests (a bare tool becomes bin-able; the store round-trip).
- [x] 1.2 `ui/src/lib/api.ts`: `setOutline`, `generateBinForTool`, `nestBins`, `BinInfo`,
  `BinOptions` (parsed from the response headers).
- [x] 1.3 `ui/src/lib/outline.ts`: `parseOutline`, `outlineBox`, `formatBinInfo` + 7 vitest.
- [x] 1.4 `BinPanel.svelte`: outline box, save; bin options (height, depth, chamfer, lip,
  magnets), generate, info line, download link.
- [x] 1.5 `BinViewer.svelte`: Threlte Canvas + OrbitControls + STLLoader, fitted to the
  mesh's bounding box.
- [x] 1.6 `ToolLibrary.svelte`: "use a sample outline" + picker reading `samples.json`.
- [x] 1.7 Three real legacy traces as fixtures in `ui/src/lib/samples.json`;
  `nix run .#demo-seed` posts them.
- [x] 1.8 `nix run .#serve` forwards flags, always sets `--ui-dir`; devshell gets node/pnpm.
- [x] 1.9 `docs/manual-testing.md`: the run recipe, the JSON shapes, the frames, defects.
- [x] 1.10 Smoke attaches an outline to a bare tool; UI tests and bundle check extended.
- [x] 1.11 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The outline endpoint | `cargo test -p sporvaerk-api --locked` | 17 passed (bare tool 409 → outline → 2×1 watertight; short outline 409) |
| Store round-trip | `cargo test -p sporvaerk-store --locked` | 14 passed |
| The parser | `cargo test` (vitest) | 13 UI tests (7 new: JSON / pairs / points / lines / refuses) |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Live loop | `sporvaerk --port 8791 --db /tmp/mt/test.db --ui-dir <ui>` + `demo-seed` | 3 tools (115/115/224 pts) → bins 3×1, 3×1, 3×2, all watertight; 1 mm chamfer 244379.2561 mm³; nest 5×2, rotations 0,0,0 |
| `serve` app | `nix run .#serve -- --port 8792 --db /tmp/sv/db.sqlite` | listened on 8792, `/health` ok, `/` 200 text/html |
| Smoke | `nix build .#checks.x86_64-linux.backend-smoke` | PASS line names the outline → bin |
| UI checks | `nix build .#checks.x86_64-linux.ui-tests` / `ui-build` | pass; bundle carries "Generate bin" and "/outline" |
