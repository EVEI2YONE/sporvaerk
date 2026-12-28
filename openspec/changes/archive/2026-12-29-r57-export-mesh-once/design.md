# Design — r57-export-mesh-once

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `binary_stl_with_watertight(m)` extracts the mesh once, computes watertightness on that mesh and writes the bytes from it; `bin.export()` returns `(bytes, watertight)` | keep two calls (1.65 ms of a 50 ms bin, and the mesh extracted twice); a `OnceCell` on `Bin` (interior mutability on a value type for one caller pattern) | probe: one extraction vs two — the sum of the two calls vs one; a test asserts the same bytes and the same bool as the two-call path |
| 2 | Keep `Bin::stl()` and `Bin::is_watertight()` as the public API (tests and callers use them); the routes use `export()` | remove the old methods (breaks the tests that pin the watertight rule) | `cargo test -p sporvaerk-geom` all pass unchanged |
| 3 | The four STL routes each call `export()` once, replacing their `stl()` + `is_watertight()` pair | edit only one route (the others keep the waste) | grep: no `\.stl()` + `\.is_watertight()` pair left in the route bodies |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Double extraction cost | release probe | `bin.is_watertight()` 1.24 ms + `bin.stl()` 0.41 ms; build_bin 50.5 ms total (shell 12.0, lip 10.1, magnets 3.7, difference 19.4) |
