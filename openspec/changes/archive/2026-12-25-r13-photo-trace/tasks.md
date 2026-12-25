# Tasks — r13-photo-trace

- [x] 1.1 New workspace member `backend/crates/trace` (`sporvaerk-trace`) with `image`,
  `ort` (=2.0.0-rc.10, load-dynamic, ndarray), `ndarray`, `imageproc`, `sporvaerk-core`.
- [x] 1.2 `paper.rs`: `PaperSize` (A4/Letter/A3/Tabloid by name), `detect_corners` on
  luma ≥ 150 ∧ sat ≤ 0.20, 3×3 close + hole fill, largest component, minimum-area rectangle,
  corners ordered TL/TR/BR/BL; 7 tests.
- [x] 1.3 `warp.rs`: 8-unknown homography + inverse, `warp_to_sheet` at 10 px/mm capped at
  4096 px, `mm_per_px = sheet_mm.0 / out_w`; 3 tests.
- [x] 1.4 `contours.rs`: close/open, `find_contours` (Suzuki–Abe) outer/hole + parent, drop
  under `min_area_px`, Douglas–Peucker at 1.0 mm, centred on the bounding box; 3 tests.
- [x] 1.5 `model.rs`: `ModelChoice`, `ModelSlot` (lazy ONNX session), preprocess
  `[1,3,1024,1024]`, sigmoid for birefnet, min–max mask, resize back; `model_path` via
  `$SPORVAERK_MODELS`.
- [x] 1.6 `lib.rs`: `Photo`, `Corrected`, `correct_from_corners`, `correct_from_reference`,
  `min_tool_area_px`, `trace_corrected`, `outline_box`.
- [x] 1.7 `examples/photo_trace.rs` proves the chain on a real photo (not in the suite).
- [x] 1.8 Clippy clean, gate green, change written.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The trace crate's tests | `cargo test -p sporvaerk-trace` | 12 passed |
| Clippy | `cargo clippy -p sporvaerk-trace --all-targets` | 0 warnings, 0 errors |
| The gate | `nix flake check --keep-going -L` | all checks passed! |
| Real photo, sheet + scale | `photo_trace /tmp/recon/sample.jpg` | corners (240.8,226.6) (1962.7,136.0) (2091.2,2577.6) (369.3,2668.3); corrected 2100×2970, mm_per_px 0.10000 |
| Real photo, mask + outline | same run, birefnet-lite | mask 10.8 s; 1 outline, 35 pts, 0 holes, 59.9 × 199.4 mm |
| Shape check | vision: corrected photo + mask | whole pliers inside the frame; mask clean, both handles and jaws, no paper |
| Speed | `photo_trace … isnet` (earlier probe) | 379 ms inference, 336 ms load |
