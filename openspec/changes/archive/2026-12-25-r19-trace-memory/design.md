# Design - r19-trace-memory

## The measurement that decided it

`ModelSlot` keeps one ONNX session per model for the life of the process. With the CPU arena on
(the ort default), the arena holds every buffer the run allocated: measured with a probe that
loads `birefnet-general-lite.onnx` and runs one 1024² tensor, peak 6.7 GB after run 1 and the
resident set *stays* at 6.7 GB between runs, so run 2 allocates on top and the kernel kills the
process at ~8.2 GB. The shipped binary reproduces the growth on `isnet` without any probe:
RSS 1.1 GB after the first trace of the A4 fixture, 1.63 GB after the second.

## Why the arena, not a smaller model or a drop-and-reload

Three ways to stop the growth, all measured:

| option | peak (BiRefNet) | RSS between runs | warm run |
| --- | --- | --- | --- |
| arena on (today) | 6.7 GB | 6.7 GB — grows into the next run | 3.3 s |
| arena off | 5.9 GB | 0.52 GB | 5.1–8.0 s |
| drop the session after each run | 6.7 GB | 0.31 GB (after `del` + gc) | 6.0 s |

Dropping the session also frees the memory, but it re-reads and re-optimises the 224 MB model
on every trace (load 2.1–3.1 s on top of the run) and its RSS is only low because the Python
probe forced a collection; the arena setting is one builder call, needs no reload, and the
warm-run cost it shows here (5.1–8.0 s vs 3.3 s) is inside the noise of a shared 12-core WSL
(a second arena-on probe measured 5.9 s). The arena is the allocation strategy; the memory a
single run *needs* is unchanged (peak 5.9 vs 6.7 GB), only the retention goes.

## Where the knob is

`ort::execution_providers::CPUExecutionProvider::default().with_arena_allocator(false).build()`
passed through `SessionBuilder::with_execution_providers(...)`, before `commit_from_file`. The
default provider list is then replaced by this one CPU provider — which is the only provider
the build has (`load-dynamic`, no GPU features), so nothing is lost.

## Why the proof is a second run in the smoke check, not a unit test

The mask tests use a stub `Masker` (no ONNX asset in the sandbox). A test that would prove the
arena setting must actually load a model, which only the packaged binary has: the smoke check
already uploads the A4 fixture, sets the sheet scale and traces with `isnet`, so it takes a
second trace and compares `/proc/$pid/status` `VmRSS` before and after. A `VmRSS` that does not
grow between the two runs is the contract; the check has the same shape as the other volume
assertions and fails loudly with both numbers printed.
