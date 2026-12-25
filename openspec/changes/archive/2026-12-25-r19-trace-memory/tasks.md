# Tasks — r19-trace-memory

- [x] 1.1 `ModelSlot` builds its session with `CPUExecutionProvider::default()
  .with_arena_allocator(false)`; `cargo test -p sporvaerk-trace` stays green.
- [x] 1.2 `nix/checks.nix` smoke check traces the A4 fixture twice with `isnet` and asserts the
  server's `VmRSS` after the second run is not larger than after the first.
- [x] 1.3 Live check on this machine: the shipped binary's RSS after two `isnet` traces of the
  A4 fixture, and a BiRefNet run that no longer dies on the second call.
- [x] 1.4 `nix flake check --keep-going` green; docs updated if they mention the memory.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The trace suite | `nix develop .. -c cargo test -p sporvaerk-trace` (in `backend/`) | 14 passed |
| The fix in the shipped binary | `memcheck.sh` on `a4-tool.jpg`, two `isnet` traces | OLD binary RSS 1100 → 1630 MB; NEW binary 542 → 543 MB |
| The regression rule discriminates | `memred.sh` (rss2 ≤ rss1 + 150 MB) | OLD: 1090 → 1620 MB, exit 1; NEW: 541 → 542 MB, exit 0 |
| The user's symptom | `biref.sh`, two `birefnet` traces on one server | OLD: run1 200 at 6620 MB, server Killed during run 2; NEW: run1 200 9 s 883 MB, run2 200 6 s 905 MB, alive |
| The gate, and the assertion inside it | `nix flake check --keep-going`; `nix log` of `backend-smoke` | `all checks passed!`; `memory: rss 544 MB -> 544 MB across two isnet traces` |
| Docs | grep for the trace memory in `docs/`, `README.md`, `AGENTS.md`, `DECISIONS.md` | no page mentions it: nothing to update |
