# Tasks — r69-channel-drag

- [x] 1.1 Red (ui): `ui/src/lib/layout.test.ts` — `channelHalfExtent` (circle radius; 40×12 stadium rotation 0 → 20×6, rotation 90 → 6×20); `clampChannelCentre` (inside untouched; in the wall pulled to 22.6/8.6, far wall 61.4/75.4; larger than the keep-out centred).
  prove: `pnpm test -- layout.test` → 6 failed (then 3, after fixing a test's arithmetic; the helpers missing at first).
- [x] 1.2 Red (ui): `ui/src/lib/layoutState.test.ts` — `nudgeChannel` (0.5 mm, 2 mm with Shift, clamped at 61.4, ArrowUp is −y); `snapAndClampChannel` (43.2 → 45; 63.2 → 65 → clamped 61.4; Snap off keeps 43.2).
  prove: `pnpm test -- layoutState` → 8 failed / 250 passed before impl.
- [x] 1.3 `ui/src/lib/layout.ts` + `layoutState.ts` — `channelHalfExtent` (same rule as `Cut::half_extents`, rounded), `channelCentreBounds`, `clampChannelCentre`, `snapChannelCentre`, `nudgeChannel`, `snapAndClampChannel`.
  prove: `pnpm test` → 20 files / 258 passed.
- [x] 1.4 `LayoutPlane.svelte`: `channels` prop + `onchannel`; channels drawn as rotated rects (`data-testid="channel-{i}"`, `data-plane-role="channel"`) with a centre grip (`channel-grip-{i}`); pointer drag with a clamped live preview and a snap-then-clamp drop; arrow-key nudge. `BinStep.svelte`: passes `channels`, `onchannel={moveChannel}`; `moveChannel` sets the list and posts `request('keep')`. `planeCursor`/`PlaneTarget` gain `channel` → `grab`.
  prove: `pnpm check` 0/0 (after replacing a deprecated `{@const}` with a `$derived` list); browser proof below.
- [x] 1.5 Change `r69-channel-drag`: ui spec delta (prose trimmed under the 500-char strict limit), docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- layout.test` then `layoutState` | helpers missing (6 then 8 failing); after impl 258 passed |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 258 passed; 0 errors 0 warnings |
| Browser proof (drawn) | add channel on the Bahco board (2×4) | `channel-0` at `translate(42 84) rotate(0)`, rect 40×12 role `channel`, grip `channel-grip-0`; bin 332,220.1 → 328,810.2 mm³ |
| Browser proof (drag) | pointer drag right | `42 → 44.77`, bin → 328,821.5 mm³; stored channel `{x: 44.77, y: 84}` |
| Browser proof (nudge) | ArrowRight, then Shift+ArrowRight | `45.27`, then `47.27` (0.5 mm, 2 mm) |
| Browser proof (clamp) | drag 400 px left | stops at `translate(22.6 84)` = inset 2.6 + half 20 |
| Restore | `PUT /api/bins/7` channels `[]`, tool 4 holes `[]` | bins 4/7/8 channels 0; tools 4/5/7 holes 0 |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r69-channel-drag --yes` | archived as `2026-12-29-r69-channel-drag`; +1 added, ~0 modified |
