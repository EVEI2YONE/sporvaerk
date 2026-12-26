# r28 — fit the paper quad to the sheet's edges under perspective

## Why

The photo's paper corners are what set the scale, and the current detection returns a
minimum-area *rectangle*: its sides are parallel, so it cannot represent the trapezoid a
photo of a sheet always is. Measured against the luminance edge on the three sample photos,
the corner error was 26 px / 53 px / 73 px — the top of an A4 sheet was 50–90 px off, which
skews the trace's mm-per-pixel by up to 2 % and the aspect by up to 1.2 %.

tooltrace.ai gets near-perfect corners. Its client-side JS (`/api/services/paper`) sends the
photo plus the segmentation masks to its server and gets back `{corners, avg_width,
avg_height, paper_type}`; the corner geometry runs server-side. The client normalises the
corners relative to `avg_width/avg_height` and shows a "Paper is Fully in Frame" check. It
does not use a bounding rectangle anywhere.

## What Changes

- `backend/crates/trace/src/paper.rs`: `detect_corners` keeps the mask (bright & neutral),
  close/fill and largest component, adds a coarse quad from the four sharpest convex-hull
  turns (at least 5 % of the perimeter apart), then fits each side by scanning the
  full-resolution mask along its outward normal and taking the outermost paper pixel, fits
  a total-least-squares line per side and intersects adjacent lines. The minimum-area
  rectangle stays as the fallback; a corner that wanders more than 8 % of the frame diagonal
  from its coarse vertex falls back too.
- A regression test: a synthetic perspective sheet (trapezoid) gets its true corners, not
  the bounding rectangle's.
- The detection stays server-side (it is where the mask lives) — no client logic added.

## Out of scope

- The mask itself (bright & neutral) is unchanged.
- No change to the warp, the trace, the API shapes or the UI.
