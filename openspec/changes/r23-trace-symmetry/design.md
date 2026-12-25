# Design - r23-trace-symmetry

## Decision: average the halves, fit the axis automatically

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | Average the two halves after fitting the axis (taken) | — | pliers trace: raw 6880-pt ring, axis 89.46°, self-mirror IoU 0.9465; averaged ring 598 pts, area −0.1 %, IoU vs raw 0.9674, symmetry 1.0000; then DP+smooth(0.5) → 77 pts, symmetry 0.9986 |
| 2 | Keep one half and mirror it (tooltrace's `n.length > i.length`) | changes the tool's size: +1.4 % area on the same trace; discards real information | area 4053.4 vs 3997.4 mm² raw |
| 3 | Envelope (per-station outer edge) | diverges: +48.8 % area, IoU 0.5941 | apex stations have ~0 half-width |
| 4 | Symmetrise after smoothing | symmetry leaks (0.985 after DP+smooth), and a ring that no longer crosses the axis twice fails | measured |
| 5 | User-dragged axis / angle slider | tooltrace does not offer one either; the fit is sub-0.25° accurate | axis error 0.25° → IoU 0.9465 → 0.9169 |

The axis is the ring's principal axis, refined by a local search over angle (±6° in 0.1°)
and offset (±2 mm in 0.1 mm) that maximises the ring's self-mirror IoU. On the pliers trace
the principal axis is 89.38° and the optimum 89.46°: the refinement is small but the IoU is
sensitive (a 0.5° error drops it to 0.87).

**Order in the pipeline.** Enforce first, smooth second:
`symmetrize(ring) -> smooth_ring(..., level)`. Both are pure and live in
`sporvaerk-core::symmetry` / `sporvaerk-core::smooth`.

## How the symmetry is enforced

1. Convert the corrected mask ring to millimetres (the same as the trace already does).
2. Fit the axis: rotate the ring into the axis frame (x across, y along) and maximise
   `IoU(ring, mirror(ring))` over the axis angle and offset.
3. Split the ring at the axis (x = 0): exactly two crossings are required; anything else is
   `SymmetryError::NoAxis`, which the API answers as 409.
4. Resample both halves to 300 points by arc length.
5. Average them point by point, force the shared endpoints onto the axis, and mirror the
   half to close the ring. The result is symmetric to 1e-12 in the axis frame.

`SymmetryInfo { angle_deg, through: [x, y], score }` reports the axis the fit chose and the
score before enforcement (the raw trace's self-mirror IoU, 0..1), so the UI can show
"Symmetry 94.7 %".

## Why the whole ring, not a half

The two halves of a real tool are both real measurements. Averaging keeps the tool's area
(−0.1 % vs +1.4 % for keep-one-half on the pliers) and halves each side's error. A
one-sided feature is bridged — measured: a small tab inside the right grip of the pliers
(area ~50 mm²) is removed by averaging. That is the documented cost of the switch, which is
why it must be a per-trace toggle the user can see the effect of, not always-on.

## API shape

- `TraceBody { model?, level?, symmetrize? }`; `symmetrize` defaults false.
- `SmoothBody { level?, symmetrize? }`; when `symmetrize` is absent the session's stored
  flag is used. `level` outside 0..1 → 409; no stored mask → 409.
- `Traced { …, level, symmetrize, symmetry? }` where `symmetry { angle_deg, through,
  score }` is present only when symmetry was enforced.
- Store: migration 8 adds `traces.symmetrize INTEGER NOT NULL DEFAULT 0`; written with the
  outline.
- A ring the axis cannot split is a 409 with the reason (`the outline cannot be made
  symmetric: it does not cross its axis exactly twice`), never a silent fallback.

## Test first (each is a check that fails before the rule exists)

- `core::symmetry::tests`: a rectangle is already symmetric (score 1.0); a deliberately
  asymmetric L-shaped ring becomes symmetric, area within 1 %; the axis is recovered within
  0.5° on a tilted, offset ring; a ring that does not cross its axis twice is `NoAxis`; a
  ring with a hole in symmetry stays symmetric and the hole is untouched.
- `trace::contours::tests`: `trace_mask(..., symmetrize=true)` on an asymmetric mask gives a
  ring whose self-mirror IoU is 1.0 (within 1e-3) and whose bounding box matches the raw
  within 1 mm; `symmetrize=false` is unchanged from r22.
- `api`: `/trace {"symmetrize": true}` answers `symmetrize: true` and a `symmetry` object
  with `score < 1`; `/smooth {"symmetrize": true}` keeps the stored symmetry flag;
  `/trace {"symmetrize": true}` on a mask that is a full-width rectangle (so the axis fit
  finds a valid axis) succeeds; a stub mask that the axis cannot split answers 409.
