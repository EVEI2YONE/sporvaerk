# Tasks — r26-trace-shadow-trim-rule

- [x] 1.1 Measure the shipped trim against the model mask on the pliers photo: components,
  boundary pixels, holes, and what share of its removals came from inside the tool (design.md
  numbers). prove: the probe scripts in `/tmp/cmp/` (probe_trim.py, probe_damage.py, probe_truth.py).
- [x] 1.2 `trace_corrected_mask` traces the model's mask and returns it unmodified; the
  `shadow` module and its export are deleted; the r20 unit tests go with it.
  prove: `nix develop -c cargo test -p sporvaerk-trace`.
- [x] 1.3 The regression test `the_traced_mask_is_the_model_mask_unmodified` in `lib.rs`:
  a mask with a shadow-coloured fringe beside the tool comes back byte-for-byte and still
  traces to one outline. prove: `nix develop -c cargo test -p sporvaerk-trace`.
- [x] 1.4 Live check on all three photos: points, size, holes, and the mask's component
  count after the change. prove: three_photos.py against `--port 8799`.
- [x] 1.5 Overlay the fixed Rust outline against the old Python app's outline on the pliers
  photo: agreement on the tool, no drift into the shadow, no spurious loop.
  prove: final_overlay.png (magenta = Rust, green = Python).
- [x] 1.6 Gate: `nix fmt`, `cargo clippy`, `nix flake check --keep-going`, then commit and
  archive. prove: the gate's "all checks passed!" and the archive output.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Trace suite after removing the trim | `nix develop -c cargo test -p sporvaerk-trace` | 21 passed (6.5 s) |
| Full backend suite | `nix develop -c cargo test --locked` | trace 21, api 32, core 34, geom 41, store 18 — all pass |
| Clippy gate | `nix develop -c cargo clippy --release --locked --all-targets -- -D warnings` | clean |
| Shipped trim damage | probe_trim.py on the pliers photo, `birefnet-v2-lite` | model 1 component / 6,759 boundary px → trim 8,094 components / 24,157 boundary px / 20,028 px holes |
| Trim precision against the Python mask | probe_truth.py | 10 % of removals from the shadow, 90 % from inside the tool; caught 17 %, left 83 % |
| Trim seeds inside the tool | probe_components.py | 92.8 % of seeds >2 px inside the mask |
| Outline with / without trim (same mask, `smooth_ring(0.5)`) | matrix.py | 86 pts / 1048° untrimmed vs 179 pts / 4176° trimmed |
| Candidate fixes measured and rejected | matrix.py, darkfrac.py, radius_n4.py, full_rule.py | every variant worse than untrimmed on at least one of the three photos; fixed rule still shredded the teal screwdriver (68,037 px removed, 66,988 px holes) |
| Raw V2 mask excludes the cast shadow | boundary_1.py / boundary_vis.py crops | green model boundary follows the tool; the shadow sits outside it on both the pliers and the teal screwdriver |
| Resampling filter effect | resample.py | nearest vs bilinear vs Lanczos: 0.4–1.2 % IoU — left unchanged |
| Live: pliers | three_photos.py, `birefnet-v2-lite`, level 0.5 | 86 pts, 56.9 × 198.4 mm, 0 holes (was 166 pts) |
| Live: pliers 2 | same | 105 pts, 194.1 × 198.7 mm, 0 holes (was 158 pts) |
| Live: teal screwdriver | same | 106 pts, 40.0 × 200.7 mm, 0 holes (was 119 pts, 10 holes) |
| Served mask cleanliness | mask_cmp.py on `/api/traces/1/mask` | 1 component, 0 holes, 6,643 boundary px |
| Rust vs Python outline | final_overlay.py, final_overlay.png | outlines coincide on the tip, left jaw, left handle, bottoms and inner gap; on the right the Rust ring is tighter than Python (Python drifts into the shadow) and omits a spurious loop Python shows on the inner right grip |
| Gate | `nix flake check --keep-going` | all checks passed! (pre-commit, clippy, fmt, test, openspec-validate, backend-smoke) |

## Open rows

| Claim | Why it is open |
| --- | --- |
| A future model that does include a cast shadow in its mask | no trim exists any more; the measurements in `design.md` are the starting point if a model ever needs one |
| Teal/coloured plastics under the old rule | the removal fixed it by not touching the mask; there is no saturation test to maintain |
