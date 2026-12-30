# Tasks — r94-board-add-buttons-traces

- [x] 1.1 BinStep: the Board add buttons draw `ToolThumb`; spec delta; docs.
- [x] 1.2 Gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui tests | `pnpm test` | 318 passed (22 files) |
| ui check | `pnpm check` | 0 errors 0 warnings |
| build | `pnpm build` | built |
| Live buttons | browser | `add-tool-4` and `add-tool-5` each carry `add-thumb > svg > path`: 20 x 20 px, stroke-width 1, non-scaling-stroke; buttons 32 px tall |
| Text kept | browser | `+ Bahco Snipe Nose Plier`, `+ tool 5` |
| Validate | `nix run .#openspec -- validate r94-board-add-buttons-traces --strict` | valid (prose 350 chars) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r94-board-add-buttons-traces --yes` | archived as `2026-12-30-r94-board-add-buttons-traces`; ui ~1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |
