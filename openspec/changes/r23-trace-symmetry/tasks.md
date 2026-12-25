# Tasks — r23-trace-symmetry

- [x] 1.1 `sporvaerk-core::symmetry` (new): fit the mirror axis (principal axis refined over
  ±6° and ±2 mm for max self-mirror IoU), split the ring at the axis (exactly two crossings,
  else `NoAxis`), resample both halves to 300 points, average them, mirror the half;
  `enforce_about(ring, axis, clean_mm)` for a known axis; `self_mirror_iou`; `SymmetryInfo
  { angle_deg, through, score }`; `SymmetryError { NoAxis, TooShort }`.
  prove: `nix develop -c cargo test -p sporvaerk-core`.
- [x] 1.2 `trace_mask` returns `Result<_, TraceOutlineError>` and takes `symmetrize`;
  symmetry is enforced before smoothing, then the half is cleaned at 0.05 mm; `Outline`
  carries `Option<SymmetryInfo>`; `symmetrize: false` is byte-identical to r22.
  prove: `nix develop -c cargo test -p sporvaerk-trace`.
- [x] 1.3 Store: migration 8 adds `traces.symmetrize INTEGER NOT NULL DEFAULT 0`;
  `Trace.symmetrize`; `set_trace_outline(..., symmetrize)`; store test added.
  prove: `nix develop -c cargo test -p sporvaerk-store`.
- [x] 1.4 API: `TraceBody.symmetrize` (default false); `SmoothBody { level?, symmetrize? }`
  with the session's stored values as defaults; `TracedOutline.symmetry`; `NoAxis` → 409;
  +3 API tests.
  prove: `nix develop -c cargo test -p sporvaerk-api`.
- [x] 1.5 UI: `TracedOutline.symmetry` in `api.ts`; `smoothTrace(id, { level?, symmetrize? })`;
  `symmetryPercent` in `trace.ts`; "enforce symmetry" checkbox (`data-testid="symmetrize"`)
  and score (`symmetry-score`) in `TraceStep.svelte`, wired through `App.svelte`; vitest for
  `symmetryPercent`; ui-build grep for `enforce symmetry`.
  prove: `pnpm test`, `pnpm check`, `nix build .#checks.x86_64-linux.ui-build`.
- [x] 1.6 Live check on the owner's pliers photo: trace with symmetry off and on, re-smooth
  at 1.0 (flag kept), toggle off again.
  prove: `/tmp/r23_live_sym.sh` against the built binary.
- [x] 1.7 `nix flake check --keep-going` green; change archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Core suite | `cargo test -p sporvaerk-core` | 34 passed (+6 symmetry tests) |
| Trace suite | `cargo test -p sporvaerk-trace` | 24 passed (+3 symmetry tests) |
| Store suite | `cargo test -p sporvaerk-store` | 17 passed (+1 symmetry column) |
| API suite | `cargo test -p sporvaerk-api` | 30 passed (+3 symmetry routes) |
| UI type check | `pnpm check` | 0 errors, 0 warnings |
| UI tests | `pnpm test` | 52 passed (5 files, +1 `symmetryPercent`) |
| Live, symmetry ladder | `/tmp/r23_live_sym.sh` on `PXL_20261223_140003606.jpg` (birefnet-v2-lite, level 0.5) | off: 189 pts, 56.85 × 198.50 mm; on: 108 pts, 57.28 × 197.29 mm, axis 89.32°, score 0.9195; re-smooth 1.0 keeps the flag → 66 pts; toggling off returns 189 pts, 56.85 × 198.50 mm (identical to the first trace) |
| Gate | `nix flake check --keep-going` | see r23 archive commit |
