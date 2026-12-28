# Design — r50-plumb-trace

What the reference product does (read from its designer bundle, `tooltrace.ai/designer`): the
client carries no orientation code at all — no area moments, no hull, no `atan2` over an
outline — and the server's `POST /api/services/tool` answer already carries
`position_px.angle`; the client shows its negative in its manual `Angle (°)` field and adds it
to the stored rotation. Of 311 published outlines, 282 have `transformation.angle ==
−position_px.angle` (net zero), every `position_px.angle` is a multiple of 1/7°, the raw
`outline_px` long axis sits a median 0.65° from axis-aligned, and the correlation between the
reported angle and the outline's own measured tilt is ≈ 0 — the server measures it and rotates
before answering. Wide tools sit horizontal, not vertical. r50 does the same job inside the
trace pipeline at f64, and reports the number.

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | **The estimator: area-moment PCA** — shoelace second moments of the filled ring about its area centroid, holes subtracted, average-energy contour rotated by the half-angle to the principal axis | min-area bounding rectangle (the legacy auto-rotate button): on the fixture T-shape it picks the head diagonal, 71.1° against the stem's 88–91°; vertex PCA (what `symmetry::principal_angle` computes): vertex-density weighted, 99.7° on the same T; uniform-resampled boundary PCA: 96.0° on the T and no better than area PCA on the corpus; shaft/edge fit: prototype picked the wrong basin on 2 of 4 local tools (T 174.6° at a 0.39 weight share, tool 2 at 80.5°); three bounded refinement passes after PCA — min-bbox-area, width-profile sharpness, long-edge weight: each made the corpus worse (median residual 0.293 → 1.127 / 0.549 / 1.119) | over the 311 outlines of tooltrace.ai's public `/api/community` snapshots (2026-12-28), residual = degrees from axis-aligned after each candidate's correction, median / mean: area **0.293 / 1.603**, uniform 0.286 / 1.508, straight-edge 0.328 / 1.923, vertex 0.654 / 2.186, min-rect 1.250 / 2.887, none (unrotated) 0.65 / 3.09. Synthetic: `a_tilted_rectangle_reports_its_tilt` recovers 20.0°; the fixture T (tool 1/5) turns 1.4° |
| 2 | **De-skew, not force-vertical**: rotate to the nearer of vertical and horizontal (correction in (−45°, 45°]) | always to vertical (turns a horizontal caliper 90° into a tall pocket) | 311 published outlines: every wide outline (w > h) sits within a few degrees of 0° horizontal, e.g. 509×82 px at −1°; the reference's own corrections are small (median abs 1.29°). Core test `a_bar_far_from_the_axis_turns_the_short_way`: an axis 60° from +x turns +30°, not −60° |
| 3 | **Where**: in `trace_mask`, after the mm scale, the symmetry pass and the smoothing, before the bounding-box centring: rotate the ring, its holes and `symmetry` about the photo origin by the angle, then re-centre on the rotated ring's bounding box and report that centre as `origin_mm` | in the API handler (the trace crate owns geometry; the re-smooth shares `trace_mask`); rotating about the old centre and keeping `origin_mm` (the rotated box drifts off the tool's spot by up to (w−h)·sin δ / 2 — 1.4 mm on the 100 mm T at 2°) | api test `a_tilted_trace_turns_plumb_and_keeps_its_origin`: the stub's tilted bar keeps its centre within 0.6 mm; trace crate `a_tilted_bar_turns_upright_and_reports_the_angle` |
| 4 | **The angle is fixed at the trace**: stored on the session (`traces.aligned_deg`, nullable), and `POST /smooth` reuses the stored angle instead of re-measuring | recomputing on each re-smooth (a different smoothing level moves the ring's moments, so the same mask could come back a different angle; the user asked for the alignment to be fixed) | api test `a_re_smooth_at_another_level_keeps_the_stored_angle`: exact f64 equality with the traced `aligned_deg` |
| 5 | **A near-round outline is left alone**: axis ratio = sqrt(l1/l2) of the area covariance < 1.1 → rotation 0.0 | rotating anyway (a square or disc has no long axis; any rotation is noise) | 7 of 311 published outlines have ratio < 1.10; core test `a_square_has_no_plumb_rotation`; api test `a_square_trace_reports_no_rotation` |
| 6 | **UI: one plain note**, "long axis straightened by N°" (N = abs(aligned_deg) to one decimal) when ≥ 0.05, else "long axis already plumb"; no control | nothing in the UI (the user cannot see what the tracer did); a toggle (the user said the alignment should be fixed) | vitest `alignedNote`; browser proof on the trace panel |
| 7 | A hand edit (`POST /api/traces/{id}/outline`) is stored as posted and the stored `aligned_deg` is unchanged | re-plumbing a hand edit (the user is editing the plumb ring; re-rotating moves vertices under the cursor) | api test `a_hand_edit_keeps_the_stored_alignment` |
| 8 | Holes are subtracted from the area moments and rotated with the outer ring | outer ring only (a big off-centre hole would pull the axis); leaving holes unrotated (they would no longer sit inside the ring) | core test `holes_are_subtracted_from_the_area`; trace crate test that a holed tilted bar keeps its hole inside the turned ring |
| 9 | Stored tools keep their frames: nothing re-aligns a tool already in the library | a migration that re-rotates stored tools (the reference product re-aligns nothing; the change is scoped to the trace) | out of scope in the proposal; no store code touches `tools` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (core) | `cargo test --locked -p sporvaerk-core` before impl | see tasks |
| Gate | `nix flake check --keep-going` | see tasks |
