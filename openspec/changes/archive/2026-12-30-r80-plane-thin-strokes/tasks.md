# Tasks — r80-plane-thin-strokes

- [x] 1.1 `LayoutPlane.svelte`: non-scaling strokes and px widths for the pocket, channel, keep-out, floor, grid lines and the handle strokes.
  prove: browser at 1920 x 1080 and at 3440 x 1440: `vectorEffect` non-scaling-stroke, pocket 1.5 px at both.
- [x] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r80-plane-thin-strokes --strict`.
- [x] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 x 1080 | pocket stroke 0.6 mm = 2.43 px at 4.045 px/mm (about 4.9 px at 3440, where the scale is 8.175 px/mm) |
| After at 1920 x 1080 | browser | pxPerMm 4.045; pocket `1.5px` non-scaling-stroke; channel `1.5px`, dash `4px, 3px`; keep-out `1px`, dash `4px, 3px`; floor `1px`; grid `1px`; turn arrow `1.5px` |
| After at 3440 x 1440 | browser | pxPerMm 8.175 (doubled), svg 1504 px; the same widths: pocket `1.5px`, channel `1.5px`, keep-out/floor/grid `1px`, handles `1.5px` |
| Screenshot | 1920 x 1080 | the pocket outline is a hairline (1-2 px); the dashed channel and keep-out are thin; nothing else moved |
| UI | `pnpm test`; `pnpm check` | 285 passed; svelte-check 0 errors 0 warnings |
| Validate | `nix run .#openspec -- validate r80-plane-thin-strokes --strict` | `Change 'r80-plane-thin-strokes' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r80-plane-thin-strokes --yes` | archived as `2026-12-30-r80-plane-thin-strokes`; ui +1 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- CSS-only change (no new unit tests, as in r75/r76); the proof is the browser measurement at
  two pane scales plus the screenshot.
- Handle radii stay in millimetres, so the circles still scale with the pane; only their
  strokes and the outlines are fixed in screen pixels.
- The 3D view and the trace step's overlay strokes were left alone.
