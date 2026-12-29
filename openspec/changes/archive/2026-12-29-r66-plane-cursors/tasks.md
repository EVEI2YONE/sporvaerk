# Tasks — r66-plane-cursors

- [x] 1.1 Red (ui): `ui/src/lib/layout.test.ts` — `planeCursor` over pocket/rotate/remove/null; dragging wins; busy → `default`; a drag wins over busy.
  prove: `pnpm test -- layout.test` → `Test Files 1 failed | 19 passed (20)`, `Tests 4 failed | 234 passed (238)`, `planeCursor is not a function`.
- [x] 1.2 `ui/src/lib/layout.ts` — `PlaneTarget`, `planeCursor`.
  prove: `pnpm test` → 20 files / 238 passed.
- [x] 1.3 `ui/src/components/LayoutPlane.svelte` — `hover` from the svg's `pointermove` (`closest('[data-plane-role]')`), cleared on `pointerleave`; `cursor` derived from `planeCursor`; inline `style="cursor: {cursor}"`; `data-plane-role` on the pocket, rotate and remove handles; the three CSS `cursor:` rules removed.
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.4 Change `r66-plane-cursors`: ui spec delta, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- layout.test` | 4 failed / 234 passed; `planeCursor is not a function` |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 238 passed; 0 errors 0 warnings |
| Browser proof (rule) | pointermove over pocket / rotate / remove / floor | `grab`, `pointer`, `pointer`, `default` |
| Browser proof (leave) | `pointerleave` while over the pocket | `default` |
| Browser proof (drag) | pointerdown on the pocket, mid-drag, pointerup | `grabbing`, `grabbing`, back to `grab`; bin unchanged after the clamped drag |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r66-plane-cursors --yes` | archived as `2026-12-29-r66-plane-cursors`; +1 added, ~0 modified |
