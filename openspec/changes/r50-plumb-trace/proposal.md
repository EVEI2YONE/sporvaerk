# r50-plumb-trace: a traced outline lands plumb

## Why

A tool lies on the paper at whatever angle the photo caught it: the traced pocket is cut
askew, and the whole-tool rules that name a long axis (the thickness profile's default axis,
the tip and back points) point at a tilted line. The reference product straightens the
outline at trace time on its server and reports the rotation back; measured over 311 of its
published outlines the straightened ring still sits a median 0.65° off axis-aligned. The
owner asked for the same behaviour, or a more accurate one where one exists.

Area-moment PCA (filled ring, holes subtracted) is that better estimator: applied to the same
311 outlines it moves an already-straight ring by a median 0.29° — half the reference's own
residual — and no refinement pass tried on top of it improved that number.

## What Changes

- `sporvaerk-core::plumb`: the ring's long axis from its area second moments (holes
  subtracted) and the rotation, at most 45 degrees, onto the nearer of vertical and
  horizontal; an outline whose axis ratio is under 1.1 is left alone.
- `trace_mask` rotates the ring, its holes and the symmetry axis by that angle before
  centring on the bounding box; `Outline` carries `aligned_deg`.
- `POST /api/traces/{id}/trace` answers `aligned_deg` per outline and stores the largest
  outline's angle on the session; `POST /api/traces/{id}/smooth` reuses the stored angle
  instead of re-measuring it.
- The trace step's Outline section states the alignment in one line; no control.

## Out of scope

- Tools already stored are not re-aligned; the reference product re-aligns nothing either.
- No on/off switch: every trace is straightened.
- A posted hand edit is stored as given, not turned by the stored angle.
- The overlay still draws the served mask under the ring: the mask is the model's, the ring is
  the plumbed outline, and they differ by the reported rotation.
