# Design — r14-trace-api

## Why the trace state is a table, not a file

A trace session has to survive the three requests the flow makes (upload, scale, trace) and
the tool creation after it. The photo is the largest thing the API ever stores — a 3 MB jpeg
or a 4 MB corrected PNG — and the store is already SQLite with versioned migrations, so a
`traces` table with the photo as a BLOB is one migration and one connection, no second
storage path. The photo bytes are `#[serde(skip)]`, so no JSON answer ever carries them back.

## The masker seam

`ModelMasker` (a directory of `.onnx` files, one lazily-loaded session per choice) is what the
shipped binary uses. Tests cannot use it: the weights are 224 MB and would not be in the
sandbox. A `Masker` trait separates the two: the API holds `AppState.masker:
Option<Arc<dyn Masker>>`, production fills it from `$SPORVAERK_MODELS` (or the flake's baked
directory), and tests inject a stub that paints a rectangle. The stub keeps every request-shape
assertion (statuses, bodies, stored outline, tool creation) and leaves only the model's
numerical quality to the example and the smoke check.

## Ordering of the 409 and the 503

`/trace` on an unscaled trace is the user's error (409); a missing models directory is a
server configuration fault (503). The handler checks the user's precondition first, so a test
of an unscaled trace sees 409, not 503.

## The aspect tie between A4 and A3

`suggest_sheet` compares the quad's aspect against each sheet's ratio. A4 (210 × 297) and A3
(297 × 420) share the ISO √2 ratio exactly, so the nearest-ratio loop picked whichever came
first (A3). The rule is now: the smaller sheet wins unless the other is more than 1 % closer,
so a 0.714 quad suggests a4, and a 0.715 quad does not flip to a3 on noise.

## What the live run proved (PXL_20261223_140003606.jpg)

Upload → 201, corners (240.8, 226.6) (1962.7, 136.0) (2091.2, 2577.6) (369.3, 2668.3), paper a4;
`/sheet` → mode sheet, 0.1 mm/px; `/trace` isnet → outline 60.4 × 198.5 mm, 37 points;
`/to-tool` → tool id 1, 37 points; `/api/tools/1/bin` → 2×5 grid, 11940 triangles, volume
387206.5603 mm³, watertight; `/corrected` → 200 image/png, 4053125 bytes.
