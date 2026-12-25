# Enforce symmetry on a traced outline

## Why

A hand tool like pliers is mirror-symmetric, but a photo trace is not: perspective, a
one-sided highlight or a cast shadow make one half up to ~1 mm wider than the other. On the
owner's needle-nose pliers trace (2100×2970 corrected, 0.1 mm/px) the raw mask ring is
0.9465 self-mirror IoU, per-edge mirror error median 0.13 mm / p90 0.38 / max 1.22 mm, and
the centre offset reaches 2.43 mm. tooltrace.ai offers a per-tool **Enforce Symmetry**
switch; the open tracefinity clone adds axis presets and Copy/Avg. The owner asked for the
same.

## What Changes

- **`sporvaerk-core::symmetry`** holds the one rule: fit the mirror axis (maximise the
  ring's self-mirror IoU over angle ±6° of the principal axis and offset ±2 mm), split the
  ring at the axis, resample both halves, **average them** and mirror — the "same UX" as
  tooltrace, with the better half-selection they lack (their keep-one-half changes the area
  by +1.4 %; averaging keeps it to −0.1 %).
- **The trace pipeline gains a `symmetrize` flag** (`trace_mask` / `trace_corrected_mask` /
  `trace_trimmed_mask`): when on, the raw mask ring is enforced symmetric **before** the
  smoothing pass (afterwards the symmetry leaks: smoothing a symmetric ring leaves 0.985,
  symmetrising a smoothed ring drifts). A ring that does not cross the axis exactly twice
  cannot be enforced and is a 409 with a reason (never a silent fallback).
- **`POST /api/traces/{id}/trace`** takes `symmetrize` (default false); **`POST
  /api/traces/{id}/smooth`** takes an optional `level` and `symmetrize` (default: the
  session's stored values) so the toggle re-derives from the stored mask without the model.
  `Traced` carries `symmetrize` and, when on, `symmetry { angle_deg, through, score }`.
- **Store**: migration 8 adds `traces.symmetrize INTEGER NOT NULL DEFAULT 0`; the flag is
  written with the outline and read back on the session.
- **The trace step gains an "Enforce symmetry" toggle** with the fitted score ("Symmetry
  94.7 %"), re-requesting the stored mask's outline.
- Holes are left exactly as traced; the axis is the ring's principal axis (the long axis of
  an elongated tool).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `geometry`: the symmetry rule (fit, split, average, mirror).
- `backend`: `symmetrize` on trace and smooth, the symmetry info in `Traced`, the 409.
- `ui`: the Enforce symmetry toggle and its score.

## Impact

- `backend/crates/core/src/symmetry.rs` (new), `core/src/lib.rs`;
  `backend/crates/trace/src/{contours.rs,lib.rs}`; `backend/crates/store/src/lib.rs`
  (migration 8); `backend/crates/api/src/{trace_api.rs,lib.rs}`.
- `ui/src/{App.svelte,components/TraceStep.svelte,lib/api.ts,lib/trace.ts}` and tests.
- `openspec/specs/{geometry,backend,ui}/spec.md`.

## Out of scope

- A draggable axis or an angle slider (the fit is automatic; the axis is reported, not
  edited).
- Symmetrising holes.
- Manual point editing of the outline (its own change; the one-sided tab inside the grip is
  what it is for).
