# Tasks — r82-plane-focus-ring

- [x] 1.1 `LayoutPlane.svelte`: `outline: none` on the focused pocket, channel and handles; `:focus-visible` shows the element's own outline.
  prove: browser with `CSS.forcePseudoState` `focus-visible`: pocket outline none, stroke rgb(59,158,206); handle ring 2.5 px.
- [x] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r82-plane-focus-ring --strict`.
- [x] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Cause | owner screenshot, pixel scan | 12-13 px `#101010` rounded box around the pocket's bounding box, gone on blur: Chrome's `:focus-visible` outline (`auto 3px`) drawn in the SVG's user units (3 mm at 4 px/mm) |
| Before | browser | focused pocket without `:focus-visible`: `outline-style: none`; with the state the UA ring is `auto 3px` `#101010` |
| After, pocket focused | browser, `CSS.forcePseudoState` `focus-visible` | `outline-style: none`; `stroke: rgb(59, 158, 206)`, `1px` dotted; `:focus-visible` matched |
| After, channel focused | browser | `outline-style: none`; `stroke: rgb(245, 158, 11)` |
| After, handle focused | browser | `outline-style: none`; `.rot-bg` `stroke-width: 2.5px` |
| Released | browser | pocket back to `rgba(59, 158, 206, 0.55)` |
| Screenshot | 1920 x 1080, focus forced | no box around the pocket or the channel; only their dotted outlines at full colour |
| UI | `pnpm test`; `pnpm check` | 285 passed; svelte-check 0 errors 0 warnings |
| Validate | `nix run .#openspec -- validate r82-plane-focus-ring --strict` | `Change 'r82-plane-focus-ring' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r82-plane-focus-ring --yes` | archived as `2026-12-30-r82-plane-focus-ring`; ui +1 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The frame was never a drawn element: it was the browser's focus ring on the SVG control,
  which is why the DOM walk found no stroked element above 2.2 px and why it persisted until
  the next click elsewhere.
- CSS-only change; proof is the forced `:focus-visible` computed styles plus the screenshot.
