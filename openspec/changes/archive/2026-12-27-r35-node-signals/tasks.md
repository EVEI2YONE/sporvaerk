# Tasks — r35-node-signals

- [x] 1.1 `ui/src/lib/edit.ts`: `midpoints(points)` — one midpoint per edge of the closed ring; `edit.test.ts` covers the closing edge and immutability.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test'` → 11 files, 98 passed.
- [x] 1.2 `ui/src/app.css`: `--node`, `--node-edge`, `--node-create`, `--node-remove`, `--node-selected` tokens; `TraceStep.svelte` `.edit-point` rules read them; yellow removed from every editable node.
  prove: browser — vertex fill `rgb(34, 48, 69)`, stroke `rgb(215, 222, 232)`; `grep ffb74d` only on the candidate ring stroke.
- [x] 1.3 `TraceStep.svelte`: Add mode draws a smaller green dot at every edge midpoint (`edit-point midpoint`, `outline-midpoint-N`, aria-hidden, pointer-events none); Move neutral; Remove red; selected = lighter neutral + accent ring; caliper handle neutral; hint names the green dot.
  prove: browser 1280×800 on 5173 with a 49-point ring — Move 49 points / 0 midpoints, Add 49 / 49 with fill `rgb(34, 197, 94)`, Remove 49 / 0 with fill `rgb(239, 68, 68)`.
- [x] 1.4 Spec delta: MODIFIED "A point is added on the nearest edge" (midpoint dots, colour signals, all existing scenario names kept) + MODIFIED "The trace step offers an outline point editor" (unchanged text, six scenarios). Prose under 500 chars.
  prove: `nix run .#openspec -- validate r35-node-signals --strict` → valid.
- [x] 1.5 Docs + nix: `docs/manual-testing.md` §2.3 names the colours; `ui/docs/design.md` Shape's `edit.ts` line names `midpoints`; `nix/ui.nix` PASS literal adds `midpoints`.
  prove: grep of the three files.
- [x] 1.6 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Unit tests | `nix develop -c bash -lc 'cd ui && pnpm test'` | 11 files, 98 passed (midpoints 2) |
| Type check | `nix develop -c bash -lc 'cd ui && pnpm check'` | svelte-check 0 errors 0 warnings |
| Vertices neutral | browser: Move mode, first vertex | fill `rgb(34, 48, 69)`, stroke `rgb(215, 222, 232)`, r 1.36 mm |
| Add mode midpoint dots | browser: press Add point | 49 `outline-midpoint-N`, fill `rgb(34, 197, 94)`, stroke `rgb(34, 48, 69)`, r 0.84 mm (smaller than the 1.36 mm vertex), pointer-events none |
| Remove mode red | browser: press Remove point | 49 points, 0 midpoints, fill `rgb(239, 68, 68)` |
| No midpoint dots outside Add mode | browser: Move and Remove | midpoints 0 in both |
| Old yellows gone | grep of TraceStep | no `#ffd38a`, no `255, 183, 77`, `#ffb74d` only on the candidate ring stroke |
| Hint names the dot | grep | "click a green dot (or the outline) to add a point on the nearest edge" |
