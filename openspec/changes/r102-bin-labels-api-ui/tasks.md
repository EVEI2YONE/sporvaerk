# Tasks — r102-bin-labels-api-ui

- [x] 1.1 API + store + UI types/state; drawer group; plane render + drag.
- [x] 1.2 Spec; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| store | `cargo test -p sporvaerk-store` | 31 passed (migration 16; the v9 test drops `labels` too) |
| api | `cargo test -p sporvaerk-api` | 111 passed |
| ui | `pnpm check`; `pnpm test`; `pnpm build` | 0 errors 0 warnings; 334 passed; built |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r102-bin-labels-api-ui --yes` | archived |

## Notes

- Rotation is a field in the label row, not a plane handle.
- The plane draws the browser's sans/serif at the label size; the STL uses the bundled
  DejaVu faces.
