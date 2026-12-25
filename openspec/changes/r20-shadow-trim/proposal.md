# Trim a cast shadow off the traced mask

## Why

A saliency model saturates over a hard cast shadow beside a dark tool, so the mask includes
the shadow band as part of the tool and the outline bulges into it. Measured on the user's
pliers photo (2100 × 2970 corrected, 0.1 mm/px): the raw `isnet` mask is 10.84 % shadow-
coloured pixels, and the right edge at the lower handle sits ~3 mm out in the shadow. Neither
app's local tracer ever excluded it (pristine upstream 0.12.0 and the patched build trace the
same outline; the legacy docs document the bulge and say to fix it by hand in the editor).

The photo does carry the distinction: a cast shadow is *dark* but keeps the paper's hue
(ambient light dims, it does not recolour), while black rubber is dark *and* hue-shifted.
Measured: paper b/g 0.940, black rubber 0.85–0.90, cast shadow 0.95–1.02.

## What Changes

- **`sporvaerk_trace::trim_shadow`** (new `shadow` module): seeds at pixels that are dark and
  hue-shifted from the paper (tool material) and grows outward through shadow-hued pixels
  only, capped at 4 mm. A tool with the paper's own hue (neutral black, grey, white) has no
  seed and is never trimmed; a mask with no shadow is unchanged; a frame-filling tool with no
  bright background to calibrate against is left alone.
- **`trace_corrected_mask`** returns the trimmed mask beside the outlines, and the API's
  `mask_url` PNG is now that trimmed mask, so the overlay the user sees is the geometry the
  outline was taken from.
- No API shape change; no schema or migration change.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `backend`: the outline and the overlay come from a shadow-trimmed mask.

## Impact

- `backend/crates/trace/src/shadow.rs` (new), `backend/crates/trace/src/lib.rs`,
  `backend/crates/api/src/trace_api.rs`.
- 4 new unit tests in the shadow module (shadow fringe trimmed, neutral black untouched,
  no-shadow unchanged, frame-filling tool untouched).
