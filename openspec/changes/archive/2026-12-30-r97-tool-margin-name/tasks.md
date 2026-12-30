# Tasks — r97-tool-margin-name

- [x] 1.1 Rename the slider, the hint, the summaries, the testids; spec delta; docs.
- [x] 1.2 Gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui tests | `pnpm test` | 325 passed: dimensionsSummary `4 u · outer margin 5 mm · 2×5 · 84 × 210 mm`; cutoutSummary `20 mm deep · clearance 1 mm · no chamfer · tool margin 2 mm`; PARAM_HINTS key `tool_margin` (9 keys) |
| ui check | `pnpm check` | 0 errors 0 warnings |
| Live drawer | browser, bin 4 | label `Tool margin`, value 5, `tool-margin-slider` present, `padding` testid gone |
| Live summaries | browser | `20 mm deep · clearance 1 mm · chamfer 4 mm · tool margin 5 mm`; `4 u · outer margin 5 mm · 3×6 · 126 × 252 mm` |
| Spec | `nix run .#openspec -- validate r97-tool-margin-name --strict` | valid (prose 322); the first draft renamed the requirement inside MODIFIED and the archive refused it (not found) -> REMOVED + ADDED |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r97-tool-margin-name --yes` | archived as `2026-12-30-r97-tool-margin-name`; ui -1 +1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- The API and store field is still `padding`; renaming it is a `bins` column migration and ~200
  references.
- The other parametric names were reviewed and kept (see design.md).
