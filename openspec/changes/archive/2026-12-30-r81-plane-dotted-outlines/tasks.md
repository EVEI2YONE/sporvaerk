# Tasks — r81-plane-dotted-outlines

- [x] 1.1 `LayoutPlane.svelte`: dotted 1 px muted outlines for the pocket and the channel; fills 0.16; dragging fills 0.30.
  prove: browser: computed dasharray 1px/3px, width 1px, stroke rgba(...,0.55), fill 0.16; screenshot at 1920 and 3440.
- [x] 1.2 Spec deltas + docs.
  prove: `nix run .#openspec -- validate r81-plane-dotted-outlines --strict`.
- [x] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 x 1080 | pocket `stroke: rgb(59, 158, 206)`, `1.5px`, solid, fill 0.22; channel `rgb(245, 158, 11)` `1.5px` dashed 4/3, fill 0.22 |
| After at 1920 x 1080 | browser | pocket `rgba(59, 158, 206, 0.55)`, `1px`, `dasharray 1px, 3px`, cap `round`, `non-scaling-stroke`, fill 0.16; channel `rgba(245, 158, 11, 0.55)`, `1px`, `1px, 3px`, fill 0.16 |
| After at 3440 x 1440 | browser | pxPerMm 8.18 (double) and the same 1 px dotted outlines |
| No thick stroke left | browser scan | no stroked element in the 2D SVG above 2.2 px on screen (handles 1.5 px) |
| Screenshot | 1920 x 1080 | pocket reads as a faint blue fill with a dotted hairline; channels faint amber with dotted hairlines; pocket and channel still distinguishable |
| UI | `pnpm test`; `pnpm check` | 285 passed; svelte-check 0 errors 0 warnings |
| Validate | `nix run .#openspec -- validate r81-plane-dotted-outlines --strict` | `Change 'r81-plane-dotted-outlines' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r81-plane-dotted-outlines --yes` | archived as `2026-12-30-r81-plane-dotted-outlines`; ui +1 added, ~1 modified |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The thick dark rounded-rectangle frame in the owner's screenshot does not exist in the
  Rust app's DOM: the 2D pane has no stroked element above 2.2 px on screen and no dark
  frame element (checked by walking every element of `.pane-2d`). The change targets the
  element outline that does exist: the pocket and channel strokes.
- CSS-only change (no new unit tests, as in r75/r76/r80); proof is the computed styles at
  two pane scales plus the screenshot.
