# Design - r26-trace-shadow-trim-rule

## Decision: stop trimming the cast shadow off the mask (drop the r20 step from the trace path)

| # | Option | Measured result | Falsifier |
| --- | --- | --- | --- |
| 1 | Fix the rule: hue margin `+ 0.01`, re-include the anti-alias blend in the seed (4-neighbour dilation), 1 px depth per iteration capped at 4 mm, repair (fill pinholes, drop noise specks) | pliers photo: 85 pts / 1046° — clean; **but** photo 2 pliers 157 pts / 2947°, teal screwdriver 119 pts / 1737° and 148 mm² removed | — |
| 2 | Fix the rule plus a saturation ceiling on "shadow-hued" (sat < 60) | teal photo 119 pts / 1737° (1 component) — still worse than untrimmed (106 / 1280°); photo 2 105 vs 104 untrimmed | — |
| 3 | **Drop the trim from the trace path** (taken) | pliers 86 pts / 1048°, photo 2 104 pts / 1507°, teal 106 pts / 1280° — the model's own mask, unmodified | the outline carries a cast-shadow band the user can see |
| 4 | Only repair (fill pinholes below the tracer's hole threshold, drop specks below its area), no trim | identical to 3 on all three photos (repair changes nothing on a clean model mask: 86 / 104 / 106 pts) | — |
| 5 | Keep the trim as a per-trace toggle, default off | same as 3 for the default path, plus API surface for a step that damages all three sample photos | — |

## Why the trim can go

The r20 step existed to peel a cast shadow the *older* models (isnet, birefnet-general-lite)
included in their masks (r21 measured 8.45 % and 10.23 % of the mask as shadow). With
`birefnet-v2` / `birefnet-v2-lite` the mask no longer includes the cast shadow:

- photo 1 (pliers): the raw model boundary already follows the tool's own edge; the cast
  shadow sits outside it (inspected at 1:1 on the right handle and pivot).
- photo 3 (teal screwdriver, a strong shadow): the raw boundary follows the tool; the grey
  shadow band is outside it.
- the trim now removes metal more than it removes shadow. On photo 1, of the 24,057 px the
  shipped trim removed, **10 %** came from the shadow region (the pixels the Python app did
  not mask) and **90 %** from inside the tool; it caught **17 %** of the excess shadow and
  left **83 %** of it. Steel reads b/g p90 0.938 against the trim's threshold 0.930, so the
  seed fires on the metal itself — 92.8 % of the seeds sit >2 px inside the mask.
- on photo 3 the fixed rule still destroyed the mask (68,037 px removed, 66,988 px of
  holes): the tool's teal plastic is "bluer than paper" too, so no hue test separates it
  from a shadow. That settled option 3 over options 1 and 2.

## The outline consequences (same photo, `birefnet-v2-lite`, level 0.5)

| mask source | photo 1 pliers | photo 2 pliers | photo 3 teal screwdriver |
| --- | --- | --- | --- |
| model mask, untrimmed (taken) | 86 pts, 1048° | 104 pts, 1507° | 106 pts, 1280° |
| shipped trim (r20) | 179 pts, 4176°, 127 holes | — | damage: 68,037 px removed, 66,988 px of holes |
| fixed rule, no sat ceiling | 85 pts, 1046° | 157 pts, 2947° | 119 pts, 1737°, 10 comps |
| fixed rule, sat < 60 | 85 pts, 1046° | 105 pts, 1506° | 119 pts, 1737° |

No variant of the trim beats leaving the mask as the model returned it on all three photos.
The mask is served exactly as the model produced it and the outline is traced from it.

## What changes in the code

- `trace_corrected_mask` no longer calls `trim_shadow`; it traces the model mask directly
  and returns it unmodified beside the outlines. The `shadow` module is deleted
  (`backend/crates/trace/src/shadow.rs`), its `pub mod shadow;`/`pub use` lines and the four
  r20 tests that only exercised it go with it.
- One test in `lib.rs` pins the new rule: a mask whose edge lies on shadow-coloured pixels
  comes back byte-for-byte and still traces to one outline.
- No repair step: measured identical to no step at all on the three photos (86 / 104 / 106
  pts), and the contour tracer already drops regions under the minimum area and holes under
  a quarter of it.
- Resampling filter: unchanged (nearest). Bilinear/Lanczos measured 0.4–1.2 % IoU gain — not
  worth a change.

## Numbers (live, `birefnet-v2-lite`, level 0.5, after the change)

- photo 1: 86 pts, 56.9 × 198.4 mm, 0 holes, median segment 1.24 mm (shipped build: 166 pts,
  56.6 × 198.2 mm, median segment 0.61 mm)
- photo 2: 105 pts, 194.1 × 198.7 mm, 0 holes (shipped: 158 pts)
- photo 3: 106 pts, 40.0 × 200.7 mm, 0 holes (shipped: 119 pts, 10 holes)
- served mask on photo 1: 1 component, 0 holes, 6,643 boundary px (shipped: 8,094 / 20,028 /
  24,157)
- overlay vs the Python app (photo 1): the outlines coincide on the tip, left jaw, left
  handle, bottoms and inner gap; on the right the Rust ring is tighter than Python's (Python
  drifts into the shadow) and omits a spurious loop Python shows on the inner right grip.
