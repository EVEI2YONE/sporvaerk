# r26-trace-shadow-trim-rule

The shadow trim eats the tool's own metal and shreds the traced outline. Remove it from the
trace path: the BiRefNet V2 mask no longer includes the cast shadow.

## Why

The owner compared the Rust app against the old Python (Tracefinity 0.12.0) on the same
pliers photo. Rust produced a ragged, blocky outline; Python's `isnet` — a weaker model —
produced a clean one. The model is not the cause: `trim_shadow` (r20) runs on the model's
mask and shreds it before contouring.

Measured on the pliers photo, `birefnet-v2-lite`, 0.1 mm/px:

- model mask: **1 component**, 6,759 boundary px, 1 hole (406 px)
- after `trim_shadow`: **8,094 components** (8,088 of them ≤ 50 px), 20,028 px of holes,
  24,157 boundary px — 3.6× the edge

The rule's seed is `shadow & near_tool`, with
`shadow = mask && lums < 0.85 * paper_lum && hues >= paper_hue - 0.01`. Steel reads hue
p90 **0.938** against that threshold of **0.930**, so the seed fires on the tool's own
metal, and 92.8 % of the seeds sit **>2 px inside the mask** — they are not shadow at the
rim. Against the Python app's mask as the shadow-free reference: of the 24,057 px the trim
removed, **10 %** came from the shadow region and **90 %** from inside the tool; it caught
**17 %** of the shadow and left **83 %** of it.

The same model mask through Rust's own `smooth_ring(0.5)`:

| | points | total turning | max turn | median segment |
|---|---|---|---|---|
| untrimmed | 86 | 1048° | 39° | 1.21 mm |
| shipped trim | 179 | 4176° | 93° | 0.61 mm |

## What Changes

- `trace_corrected_mask` traces the model's mask as it came from the model; the
  `shadow` module and its `trim_shadow` step are removed (`backend/crates/trace/src/shadow.rs`,
  its export in `lib.rs`, and the r20 tests that only exercised it).
- The r20 requirement is removed from `openspec/specs/backend/spec.md` and replaced by the
  rule that the served mask is the model's mask.
- A regression test pins the new rule: a mask whose shadow-coloured fringe sits beside a
  tool is traced with that fringe intact (the r20 behaviour, reversed).
- Nothing else changes: the API, the UI, the store and the two models are untouched.

## Capabilities

### Modified Capabilities

- `backend`: the traced mask requirement (a cast shadow is no longer trimmed; the mask is the
  model's own).

## Impact

- `backend/crates/trace/src/{shadow.rs (deleted), lib.rs}` — the trace path.
- `openspec/specs/backend/spec.md` (the shadow-trim requirement).
- No API, UI, store or model change.

## Out of scope

- A shadow trim for a future model that does include a cast shadow. The reason for removing
  it is recorded in `design.md` with the measurements, so a re-introduction starts from the
  numbers rather than from the r20 assumption.
- Re-sampling filters (nearest vs bilinear vs Lanczos measured 0.4–1.2 % IoU: not changed).
