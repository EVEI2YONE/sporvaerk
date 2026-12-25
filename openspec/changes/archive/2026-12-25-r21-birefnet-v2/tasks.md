# Tasks — r21-birefnet-v2

- [x] 1.1 `ModelChoice` = `BirefnetV2` (`birefnet-v2`) and `BirefnetV2Lite`
  (`birefnet-v2-lite`); old names removed; 2 model tests (round-trip, removed names unknown).
- [x] 1.2 `trace_mask` returns outlines largest-first; 1 test (`the_largest_outline_comes_first`).
- [x] 1.3 `nix/models.nix`: the two V2 ONNX exports by sha256, md5 cross-check; `nix build .#models`.
- [x] 1.4 UI model select, default model, API tests, smoke check and app docs name the V2 models.
- [x] 1.5 Live check on the probe photo: both models and the default in the built binary.
- [x] 1.6 `nix flake check --keep-going` green; OpenSpec change archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Trace suite | `cargo test -p sporvaerk-trace` | 21 passed |
| API suite | `cargo test -p sporvaerk-api` | 23 passed |
| UI suite | `pnpm test` / `pnpm check` | 50 passed / 0 errors, 0 warnings |
| Models derivation | `nix build .#models` | 2 files, md5 cross-check passed |
| Live, lite | `/trace {"model":"birefnet-v2-lite"}` on the probe photo | 4 s, 1 outline 56.9 × 198.8 mm, 61 pts |
| Live, full | `/trace {"model":"birefnet-v2"}` | 11 s, 1 outline 56.7 × 198.5 mm, 57 pts |
| Live, default | `/trace {}` | `model` = `birefnet-v2` |
| Gate | `nix flake check --keep-going` | all checks passed! |
| Smoke check with the new model | `nix log` of backend-smoke | `traced by birefnet-v2-lite to a 96x138 mm outline`; `memory: rss 740 MB -> 746 MB across two birefnet-v2-lite traces` |
