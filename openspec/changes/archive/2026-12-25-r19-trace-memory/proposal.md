# Bound the tracing model's memory between runs

## Why

The mask session's CPU arena retained every buffer a trace allocated: after one BiRefNet run
the server held ~6.7 GB, and a second trace on the same server was OOM-killed mid-run
(`Out of memory: Killed process … (sporvaerk) anon-rss:8.1 GB` in the 16 GB WSL). The user saw
`/api/traces/{id}/trace` die with no response. Measured on this machine, arena on: BiRefNet
peak 6.7 GB, RSS after the run 6.7 GB; ISNet RSS 1.1 GB after run 1 and 1.6 GB after run 2 in
the shipped binary. The fix is to stop the session holding the arena between runs.

## What Changes

- **The mask session runs with the CPU arena disabled** (`CPUExecutionProvider::with_arena_allocator(false)`
  on the session builder). Buffers are freed when the run ends, so RSS returns to the ~0.5 GB
  baseline between runs instead of growing without bound.
- **A regression test runs the model twice** and asserts the second run's resident set does
  not grow past a bound, so the arena cannot be re-enabled without the check failing.
- No behaviour change to the mask itself: the same model, same input, same output.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `backend`: adds a requirement that a repeated trace releases its memory.

## Impact

- `backend/crates/trace/src/model.rs` — session builder.
- `nix/checks.nix` — the smoke check runs two traces and reads RSS between them.
- No API change; no schema or migration change.
