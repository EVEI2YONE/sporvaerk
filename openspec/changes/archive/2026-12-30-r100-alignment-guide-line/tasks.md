# Tasks — r100-alignment-guide-line

- [x] 1.1 Guide over everything, glow + dash, Shift line; spec.
- [x] 1.2 Gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui | `pnpm check`; `pnpm test`; `pnpm build` | 0/0; 334 passed; built (bundle carries align-glow and align-guide) |
| Spec | `nix run .#openspec -- validate r100-alignment-guide-line --strict` | valid |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r100-alignment-guide-line --yes` | archived as `2026-12-30-r100-alignment-guide-line` |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The guide is the last element before `</svg>`: it paints over the pockets, the margin bands
  and the channels.
- A drag with a synthetic pointerId cannot be replayed in the browser harness (setPointerCapture
  rejects it and the CDP input call timed out), so the live check of the line is the owner's
  own drag.
