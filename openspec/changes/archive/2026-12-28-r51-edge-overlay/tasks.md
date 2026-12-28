# Tasks — r51-edge-overlay

- [x] 1.1 Red: `ui/src/lib/viewer.test.ts` written against `./viewer` before the helper exists (`edgeOverlay`, `edgeColor`, `disposeOverlay`).
  prove: `nix develop -c pnpm --dir ui test -- viewer` → 1 failed: `Failed to load url ./viewer`.
- [x] 1.2 `ui/src/lib/viewer.ts` — `edgeOverlay(geometry, mode)` builds a `LineSegments` from `new EdgesGeometry(geometry, 30)` with a `LineBasicMaterial` in the mode colour, name `edge-overlay`; `disposeOverlay(null | lines)` frees geometry and material; `edgeColor(mode)` maps solid → `#1e3d5c`, edges → `#5ab4de`; `EDGE_THRESHOLD_DEG` stays one constant in `lib/trace.ts` and is imported.
  prove: `nix develop -c pnpm --dir ui test` → 16 files, 190 passed (5 new); `pnpm check` 0 errors 0 warnings.
- [x] 1.3 `BinViewer.svelte` — the `<Edges>` child is gone; an `$effect` over `geometry` and `mode` builds `edgeOverlay`, disposes the previous overlay and swaps `<T is={overlay}>` beside the mesh in the rotated group; `onDestroy` disposes the last one.
  prove: `pnpm check` 0/0; browser probe on 5173 below.
- [x] 1.4 Browser proof — scene graph read via the three.js devtools hook: one `LineSegments` named `edge-overlay`; its bounds equal the mesh bounds before, after growth (3x5 → 5x5) and after shrink (5x5 → 3x5); the mode toggle recolours the overlay with the mesh.
  prove: browser probe transcript below.
- [x] 1.5 Docs + nix: `ui/docs/design.md` names `lib/viewer.ts`; `docs/manual-testing.md` notes the overlay redraws with the bin; `nix/ui.nix` PASS literal adds `edgeOverlay`, bundle grep `edge-overlay`.
  prove: grep.
- [x] 1.6 Change `r51-edge-overlay`: proposal, design, tasks, `specs/ui/spec.md` (ADDED requirement with 3 scenarios); validate; `nix fmt`; stage; gate; commit; archive; `validate --all --strict`.
  prove: `nix run .#openspec -- validate r51-edge-overlay --strict`; `nix flake check --keep-going`; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (UI) | `nix develop -c pnpm --dir ui test -- viewer` | 1 file failed: `Failed to load url ./viewer` |
| Helper tests | `nix develop -c pnpm --dir ui test` | 16 files, 190 passed (5 new) |
| Types | `nix develop -c pnpm --dir ui check` | svelte-check 0 errors 0 warnings |
| Browser: overlay is the mesh's | 5173, scene hook, 3x5 bin | mesh 17932 tris bounds `[-62.8,-104.8,0,62.8,104.8,32.4]`; one `edge-overlay` 18196 verts same bounds |
| Browser: overlay grows | press `+ tool 5` → 5x5 | mesh 28940 tris `[-104.8,-104.8,0,104.8,104.8,32.4]`; one `edge-overlay` 29398 verts same bounds |
| Browser: overlay shrinks | remove tool 7 → 3x5 | mesh 17948 tris `[-62.8,-104.8,0,62.8,104.8,32.4]`; one `edge-overlay` 18204 verts same bounds |
| Browser: mode toggle | Edges ↔ Solid | overlay colour `#1e3d5c` ↔ `#5ab4de` with the mesh `#5ab4de` ↔ `#27272a`; bounds unchanged |
| Gate | `nix flake check --keep-going` | `running 8 flake checks` → `all checks passed!` |
| Archive | `nix run .#openspec -- archive r51-edge-overlay --yes` | `Totals: + 1, ~ 0, - 0` → archived as `2026-12-28-r51-edge-overlay` |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 specs passed, 1 failed: the unrelated open change `r50-plumb-trace` (empty delta, present before this change) |
