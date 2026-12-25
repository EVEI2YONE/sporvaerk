# Tasks — r14-trace-api

- [x] 1.1 Store migration 5 (`traces` table), `Trace`/`Reference`, the seven trace methods;
  photo bytes `#[serde(skip)]`; 1 store test.
- [x] 1.2 `Masker` trait + `ModelMasker` (per-choice lazy sessions); `Photo::from_bytes`,
  `suggest_sheet` (+1 test), `mask_and_trace`, `corrected_png`, `sniff_image_type`.
- [x] 1.3 `trace_api.rs`: the seven routes, `AppState.masker`, `ServiceUnavailable`,
  `lock_store`, model on a blocking thread, the 409-then-503 ordering.
- [x] 1.4 Five api tests with a stub masker: upload/corners/paper, sheet scale 0.1 mm/px,
  reference 0.25 mm/px and its two refusals, stub outline → tool → bin, the refusal matrix.
- [x] 1.5 `nix/models.nix` (two FODs, md5 check, `ortLib`); `backend.nix` bakes
  `SPORVAERK_MODELS_DEFAULT` and `ORT_DYLIB_PATH`; `main.rs` falls back to the baked lib path.
- [x] 1.6 `tests/fixtures/a4-tool.jpg` from `main`; the smoke check uploads it, sets the
  sheet, traces with isnet, stores a tool and proves its bin watertight.
- [x] 1.7 Live run on the user's photo and on the fixture; clippy clean; gate green.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The suite | `cargo test` (api/store/trace) | 22 api + 15 store + 13 trace |
| Clippy | `cargo clippy --all-targets` | 0 warnings |
| The gate | `nix flake check --keep-going -L` | all checks passed! |
| The smoke binary | `nix build .#checks.x86_64-linux.backend-smoke` | PASS incl. the trace flow |
| Live photo flow | `sporvaerk --port 8793` + the photo | 201 corners · paper a4 · 0.1 mm/px · isnet outline 60.4 × 198.5 mm (37 pts) · tool 1 · bin 2×5, 11940 tris, 387206.5603 mm³, watertight · corrected PNG 4053125 B |
| Live fixture flow | `sporvaerk --port 8794` + `tests/fixtures/a4-tool.jpg` | 2800×3670, corners on the sheet, paper a4, 0.1 mm/px, isnet outlines 96.1 × 138.2 mm (16 pts) + 7.7 × 7.7 mm (8 pts) |
