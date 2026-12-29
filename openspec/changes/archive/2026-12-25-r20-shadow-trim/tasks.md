# Tasks — r20-shadow-trim

- [x] 1.1 `shadow` module: `trim_shadow(photo, mask, mm_per_px)` seeds at hue-shifted dark
  tool pixels, grows through paper-hued dark pixels, capped at 4 mm; 4 unit tests (fringe
  trimmed, neutral black untouched, no-shadow unchanged, frame-filling tool untouched).
- [x] 1.2 `trace_corrected_mask` returns `(outlines, trimmed_mask)`; `trace_corrected` stays
  as the outline-only wrapper; the API's mask PNG is built from the trimmed mask.
- [x] 1.3 Live check on the user's photo: trace with `isnet` and `birefnet`, read the served
  mask PNG, measure shadow share / precision / recall.
- [x] 1.4 `nix flake check --keep-going` green; OpenSpec change archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Shadow module unit tests | `cargo test -p sporvaerk-trace shadow` | 4 passed (0.01 s) |
| Trace + API suites | `cargo test -p sporvaerk-trace -p sporvaerk-api` | trace 18, api 23 |
| Live trace, isnet | `/api/traces/1/trace {"model":"isnet"}` on the user's photo | 1 s, 1 outline 60.2 × 198.5 mm, 75 pts |
| Live trace, birefnet | same, `birefnet-general-lite` | 10 s, 1 outline 60.4 × 199.4 mm, 76 pts |
| Shadow share of the served mask | `isnet` raw vs trimmed, shadow-coloured px of the mask | 10.84 % -> 4.44 % |
| Precision / recall vs the rubber-hue proxy | same | 0.695 -> 0.758 / 0.720 -> 0.719 (unchanged) |
| Tool-hue pixels removed | removed px whose b/g < 0.91 | 0.18 % of the tool-hue pixels |
| Right edge pull-in | mask right edge, raw vs trimmed, rows y=1000..2300 | 0.0-3.4 mm, left edge unchanged |
| Gate + archive | `nix flake check --keep-going`; `openspec archive r20-shadow-trim` | green; archived (receipt commit 8813cac); the row was left open in that record and is ticked here |
