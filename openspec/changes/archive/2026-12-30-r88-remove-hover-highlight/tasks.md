# Tasks — r88-remove-hover-highlight

- [x] 1.1 `LayoutPlane.svelte`: `doomed` state, handle enter/leave, `doomed` classes, danger CSS.
  prove: browser below.
- [x] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r88-remove-hover-highlight --strict` -> valid.
- [x] 1.3 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | pocket `fill rgba(59, 158, 206, 0.16)`, `stroke rgba(59, 158, 206, 0.55)`, `1px, 3px`; the handle filled on `:hover` only |
| Tool hover | `pointerenter` on `remove-5` | class `pocket doomed`; `fill rgba(255, 138, 128, 0.24)`, `stroke rgb(255, 138, 128)`, `stroke-dasharray: none` |
| Leave | `pointerleave` on `remove-5` | back to `fill rgba(59, 158, 206, 0.16)`, `stroke rgba(59, 158, 206, 0.55)`, `1px, 3px` |
| Channel hover | `pointerenter` on `channel-remove-0` with two channels | channel 0 `doomed` (danger fill/stroke, dashes off); channel 1 untouched `rgba(245, 158, 11, 0.16)` / `rgba(245, 158, 11, 0.55)` |
| Handle itself | CDP `CSS.forcePseudoState` `hover` on `remove-5` | `.rem-bg` fill `rgb(255, 138, 128)`, `.rem-x` stroke `rgb(22, 26, 34)` (panel) |
| Screenshot | 1920 x 1080 | hovered channel reads as a red tint with a solid red outline; the other stays amber dotted; clear on the dark floor |
| UI | `pnpm test`; `pnpm check`; `pnpm build` | 293 passed; svelte-check 0/0; built |
| Validate | `nix run .#openspec -- validate r88-remove-hover-highlight --strict` | `Change 'r88-remove-hover-highlight' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r88-remove-hover-highlight --yes` | archived as `2026-12-30-r88-remove-hover-highlight`; ui +1 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The highlight is driven by `doomed` state (`pointerenter`/`pointerleave`) rather than CSS
  `:has()`: a pocket's remove handle is inside the placed group, but a channel's remove handle
  is a sibling of the channel group, so a selector could not reach the channel.
- The temporary second channel added to test the single-channel highlight was removed again;
  the board is as the owner left it.
