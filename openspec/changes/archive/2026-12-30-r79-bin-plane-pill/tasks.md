# Tasks — r79-bin-plane-pill

- [x] 1.1 Red test: `binShortcuts.test.ts` (rows, V/C/G/? matching, modifiers).
  prove: `pnpm test -- binShortcuts` failed (`Cannot find module './binShortcuts'`).
- [x] 1.2 `binShortcuts.ts`, generic parts (`Kbd`, `Pill`, `PillButton`, `PillField`), `BinPlanePill.svelte`, the three icons.
  prove: `pnpm test` 285 passed; `pnpm check` 0 errors 0 warnings.
- [x] 1.3 `BinStep.svelte`: pill in the 2D pane, plane keys, drawer loses the Snap select and + Add channel.
  prove: browser: pill centred at the top of the pane, controls work, drawer Board group has neither.
- [x] 1.4 Spec deltas + docs + `nix/ui.nix` bundle grep.
  prove: `nix run .#openspec -- validate r79-bin-plane-pill --strict`.
- [x] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (ui) | `pnpm test -- binShortcuts` | `FAIL src/lib/binShortcuts.test.ts`; `Cannot find module './binShortcuts'`; 1 failed \| 21 passed |
| UI | `pnpm test`; `pnpm check` | 285 passed; svelte-check 0 errors 0 warnings |
| Pill | browser at 1920 x 1080 | `plane-pill`, role toolbar, `aria-label="Layout plane"`, centre offset 0 px from the 2D pane, top 8 px, height 41 px |
| Pill buttons | browser | Select `aria-pressed=true` (title "Select and move placed tools and channels (V)"); Channel; Snap select inside the pill; Recenter; keyboard icon `aria-label="Keyboard shortcuts"` |
| Drawer | browser | no `snap-step` in the drawer; no `add-channel` anywhere; `fit-grid`, `new-bin`, `bin-undo`, `bin-redo`, `clear-channels` still in the drawer |
| G key | browser | snap select 0 -> 1 -> 0 on two presses; a G typed into the stations textarea leaves it at 0 |
| ? key | browser | panel opens with 4 rows (Select V, Channel C, Snap G, Keyboard shortcuts ?); the keyboard button is `aria-pressed=true`; ? again closes it |
| C key | browser | channel rows 1 -> 2; the posted layout carries `grid_x: 4, grid_y: 2` |
| Recenter | browser | posts a layout request without a grid (the fit mode); grid summary unchanged at `4 u · 4×2 · 168 × 84 mm` |
| V key | browser | Select stays pressed |
| Screenshot | 1920 x 1080 | pill centred over the 2D pane, key list under it readable and unclipped, no bad overlap |
| Validate | `nix run .#openspec -- validate r79-bin-plane-pill --strict` | `Change 'r79-bin-plane-pill' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r79-bin-plane-pill --yes` | archived as `2026-12-30-r79-bin-plane-pill`; ui +1 added, ~2 modified |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The validator requires a MODIFIED block to keep the current spec's scenario names, so the
  channel-add scenario keeps its name `A channel is added from the Board group` while its
  WHEN now names the pill (and the C key).
- Generic parts (`Pill`, `PillButton`, `PillField`, `Kbd`) carry no bin state and take a
  `class`; they reuse `Icon`, `chordLabel` and `ariaShortcut`. The trace step's dock still
  uses its own `dock-btn` markup (out of scope here).
- Recenter runs the same fit as the drawer's Fit grid button, which stays in the drawer as
  the owner asked, so the two buttons currently share one action.
