# Tasks — r68-notch-search

- [x] 1.1 Red (ui): `ui/src/lib/holes.test.ts` — `notchDip` over a dented wide outline (centre at the dent, mouth 40, sagitta 18), a plain rectangle (null), a deep taper (null), a shallow ripple (null), a concavity off the long edge (null), two dents (deeper wins), a tall dent (rotation 90 on the left edge); `notchFromOutline` places the 44 × 26 notch at the dent, falls back to the midpoint on a rectangle, `null` on `[]`.
  prove: `pnpm test -- holes` → `Test Files 1 failed | 19 passed (20)`, `Tests 10 failed | 240 passed (250)`.
- [x] 1.2 `ui/src/lib/holes.ts` — `NOTCH_DIP_MIN_MM`, `NOTCH_DIP_MAX_MM`, `NOTCH_EDGE_TOL_MM`, `NotchDip`, `notchDip`, `notchFromOutline`.
  prove: `pnpm test` → `Test Files 20 passed (20)`, `Tests 250 passed (250)`; `pnpm check` 0/0.
- [x] 1.3 UI: `BinStep.svelte` `addNotch` uses `notchFromOutline(tool.outline)` (import swapped from `notchAtLongEdge`; button title updated).
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.4 Change `r68-notch-search`: ui spec delta, docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Probe (calibration) | node on the 3 real outlines | inward-depth rule fired on the pliers' jaw taper (39.9 mm); reflex-run rule without the edge test fired on the handle gap (sag 19.4, 19 mm off-edge); narrowed rule: 0 qualifying runs on all 3 |
| Red (ui) | `pnpm test -- holes` | 10 failed / 240 passed |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 250 passed; 0 errors 0 warnings |
| Browser proof (dent) | tool 14, dent at x=25 on the top edge, `+ Add notch` | stored hole `x=25, y=-20, rotation 0, 44×26` — at the dent, not the midpoint (x=0) |
| Browser proof (centre dent) | tool 13, dent at x=0 | stored hole `x=0, y=-20` (206,467.3 → 190,742.0 mm³) |
| Browser proof (no dip) | Bahco Snipe Nose Plier (tool 4), `+ Add notch` | stored hole `x=-20.14, y=0, rotation 90` — the left-edge midpoint fallback |
| Restore | clear tool 4's holes, `DELETE /api/tools/13` and `/14` | tools back to 3 (ids 4, 5, 7), no holes, statuses 200/204/204 |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r68-notch-search --yes` | archived as `2026-12-29-r68-notch-search`; +1 added, ~0 modified |
