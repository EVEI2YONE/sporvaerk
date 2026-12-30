# Tasks — r76-bin-view-fit

- [x] 1.1 `BinStep.svelte`: `.pane { position: relative }`, `.fill { position: absolute; inset: 0; display: grid }`, wrap both pane children; `.placeholder { margin: auto }`.
  prove: browser at 1920 x 1080: no page scroll, panes inside the viewport, 2D plane fully drawn.
- [x] 1.2 Spec delta + docs: `ui` ADDED requirement; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r76-bin-view-fit --strict`.
- [x] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 x 1080 | page 1447 px; layout 1383; split 1358; pane 1358; svg sized by the 2x4 bin aspect |
| After (1920 x 1080) | browser measurements | docScroll 1080 = viewport; layout 51..1031 (980); split 955; pane2d 955; svg 953; viewer 955; drawer footer 980..1030 |
| After (1440 x 900) | browser measurements | docScroll 900 = viewport; layout 51..851 (800); panes 775; svg 773 |
| Pointer mapping | `svg.getScreenCTM()` | uniform scale 5.177 on both axes (meet letterbox), so mm mapping is unchanged |
| Screenshot | 1920 x 1080 | no page scrollbar; drawer, 2D plane and 3D view all inside the fold; 2x4 bin fully drawn, not clipped or stretched; 3D fills its pane |
| UI | `pnpm test`; `pnpm check` | 270 passed; svelte-check 0 errors 0 warnings |
| Validate | `nix run .#openspec -- validate r76-bin-view-fit --strict` | `Change 'r76-bin-view-fit' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r76-bin-view-fit --yes` | archived as `2026-12-30-r76-bin-view-fit`; ui +1; +1 added, ~0, -0 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- The drawer keeps its own `calc(100vh - 100px)` height and internal scroll.
- The home and trace steps are unchanged.
