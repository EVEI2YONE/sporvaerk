# Design — r39-layout-keepout

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The inset the cut kept is reported, not derived: `POST /api/bins/layout` and `POST /api/tools/{id}/bin` both answer `x-sporvaerk-inset-mm` — `2.6000` with the stacking lip, `1.6000` without | Hardcoding 2.6 in the UI (the lip is optional and 2.6 is a `sporvaerk-core` constant; the UI may not own it) | api test `a_bin_answer_reports_the_inset_its_cut_kept`; live curl on 8787 for both routes × lip on/off |
| 2 | `layout_bin` hoists its `bin_interior_inset(1.6, stacking_lip)` above the fit/`named` match so the value exists on both paths and is the one the cut used | Reading `spec.wall_thickness` after the spec is built (the request has no wall thickness; 1.6 is what the handler passed to `auto_size` already) | same test: lip on → 2.6000, lip off → 1.6000 (a hardcoded 2.6 would answer 2.6000 for both) |
| 3 | `insetMm` is the **last, optional** parameter of `clampPlacement`, `dragPlacement`, `turnPlacement` (default 0) | A required parameter (would rewrite every r37 assertion for nothing) | r37 tests in `layout.test.ts` pass unedited; `layoutMulti.test.ts` pins inset 0 to the r37 results `(20, 10)` / `(106, 158)` |
| 4 | `clampPlacements(list, grid, outlines, insetMm)` clamps one placement at a time, pure (new array, input untouched), leaving one that fits identical; no overlap rule | A joint packer with an overlap check (the generator unions overlapping pockets into a watertight cut; a rule there is a separate decision) | `clampPlacements` tests: out-of-bounds tool clamped, fitting sibling deep-equal to input, input list unchanged, order and length kept |
| 5 | A tool wider or taller than the interior is centred on that axis (`half = min(half, interior/2)`) rather than producing an inverted range | Refusing the placement (the plane should still show the tool) | test: a 200 × 20 outline in a 126 × 168 grid → `x_mm` 63 |
| 6 | `parseInset` and `parsePlacements` read the two headers and return `null` for empty or malformed input — a caller keeps what it has instead of adopting an empty list | Throwing; returning `[]` | tests over `null`, `''`, `'garbage'`, `'3:1:2'` → null; the real r38 header string parses to two placements in order |
| 7 | `BinInfo` carries the raw header strings (`placements`, `inset`); the pure parsers stay in `layout.ts` | Parsing inside `api.ts` (the client would own a rule; the header parser is testable on its own in vitest) | svelte-check 0/0; vitest 13 files / 122 passed |
| 8 | The UI spec requirement for the interior clamp is **not** added here — the plane still clamps to the board until the wiring step reads the header | Adding a ui requirement now (the running app would not honour it — the spec would be false) | ui spec untouched; only geometry gains "A bin answer reports the inset its cut kept" |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (UI) | `pnpm test -- layoutMulti` before the helpers | 10 of 12 failed: `interiorBounds/clampPlacements/parseInset/parsePlacements is not a function` |
| UI green | `pnpm test` | 13 files, **122 passed** (layout 10 + layoutMulti 12); `pnpm check` 0 errors 0 warnings |
| Backend green | `cargo test --locked -p sporvaerk-api` | **39 passed** (+1: `a_bin_answer_reports_the_inset_its_cut_kept`) |
| Clippy | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| Live, lip on | `curl` layout and `/bin` on 8787 | `x-sporvaerk-inset-mm: 2.6000` on both |
| Live, lip off | same with `stacking_lip: false` / `?stacking_lip=false` | `x-sporvaerk-inset-mm: 1.6000` on both |
