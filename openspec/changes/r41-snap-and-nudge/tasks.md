# Tasks — r41-snap-and-nudge

- [x] 1.1 Red: `layoutState.test.ts` gains `snapValue`, `snapPlacement`, `snapAndClamp`, `nudgePlacement` tests (10 new) — failed on `is not a function` before the helpers existed.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test -- layoutState'` → red, 122 old tests still pass.
- [x] 1.2 `ui/src/lib/layoutState.ts`: `NUDGE_MM`/`NUDGE_MM_SHIFT` lifted into `zoom.ts` and re-exported, `SNAP_STEPS`, `snapValue`, `snapPlacement`, `snapAndClamp`, `nudgePlacement` (via `nudgeDelta`, y-down, clamped).
  prove: `pnpm test` → 14 files, **148 passed**.
- [x] 1.3 `LayoutPlane.svelte`: `snapStep`/`onnudge` props, snap-then-clamp in `endDrag`, `focus()` in `startDrag`, per-pocket `onkeydown` → `nudgeKey`, aria-label carries the centre in mm, `aria-keyshortcuts`.
  prove: `pnpm check` → 0/0; browser: `document.activeElement` is the pocket after a drag.
- [x] 1.4 `BinStep.svelte`: Snap select in the board bar (`Off|1 mm|5 mm`), `nudge()` with a 300 ms trailing debounce → `request('keep')`, `flushNudge()` called by `place`/`add`/`removePlaced`/`fit`.
  prove: browser — 5 ArrowLeft → 1 POST; drag after a pending burst posts the drag's own placement.
- [x] 1.5 `TraceStep.svelte` uses the shared `NUDGE_MM`/`NUDGE_MM_SHIFT` (no inline 0.5/2).
  prove: vitest 148 green; `grep -n "0.5\|2 : 0.5" TraceStep` shows only the hint text.
- [x] 1.6 Browser proof of all three behaviours (snap on, snap off, nudge, burst, wall, input guard).
  prove: see Evidence table in `design.md`.
- [x] 1.7 Docs + nix: `nix/ui.nix` PASS literal adds `snapPlacement, nudgePlacement`; `ui/docs/design.md` `layoutState.ts` line; `docs/manual-testing.md` §4 (Snap select, arrows nudge).
  prove: `nix flake check --keep-going` → all checks passed!; bundle greps unchanged.
- [x] 1.8 Change `r41-snap-and-nudge` (ui: three ADDED requirements, each under 500 chars), validate, gate, commit, archive, `validate --all --strict`, rebuild `ui/dist` + restart 8787.
  prove: `openspec validate r41-snap-and-nudge --strict` → valid; `validate --all --strict` → 13 passed; served bundle carries the new strings.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 148 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Snap 5 mm | browser | posted `75, 85`; Snap off posted `67.84, 85.32` |
| Nudge | browser | ArrowRight → x 75.8 (interior max); Shift+ArrowUp → y 83 |
| Burst | browser | 5 × ArrowLeft → one POST, −2.5 mm |
| Wall / input guard | browser | stops at 50.2; arrows in an input do nothing |
