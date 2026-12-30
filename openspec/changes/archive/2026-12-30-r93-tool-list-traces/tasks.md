# Tasks — r93-tool-list-traces

- [x] 1.1 `outlineViewBox` + `ToolThumb` `strokePx` + Tools rows draw the trace.
- [x] 1.2 Spec delta + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui tests | `pnpm test` | 318 passed (3 new: `outlineViewBox` 40 x 20 -> {x -24, y -14, w 48, h 28}; [] -> null; degenerate -> w, h > 0); first run 3 failed — the test file did not import `outlineViewBox` |
| ui check | `pnpm check` | 0 errors 0 warnings |
| build | `pnpm build` | built |
| Live rows | browser | 3 rows, each `tool-thumb > svg > path` with the tool's own outline (path d 1292 / 2110 / 709 chars), viewBox fitted to the outline |
| Stroke | browser | `stroke-width` 1.1, `vector-effect` non-scaling-stroke, computed 1.1px; rows 46 px tall |
| First run | browser + screenshot | 28 px box with the relative stroke: computed 0.42 px, the traces read as tiny dashes -> 36 px box + `strokePx` |
| Legibility | screenshot crop | plier, screwdriver and T-handle traces recognisable, aligned with the names |
| Validate | `nix run .#openspec -- validate r93-tool-list-traces --strict` | valid (prose 271 chars) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r93-tool-list-traces --yes` | archived as `2026-12-30-r93-tool-list-traces`; ui +1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |
