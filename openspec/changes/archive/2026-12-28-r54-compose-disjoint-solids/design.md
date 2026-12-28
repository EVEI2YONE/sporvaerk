# Design — r54-compose-disjoint-solids

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Compose the magnet-hole cylinders with `Manifold::compose` | leave `batch_boolean(Add)` (92 ms per bin, the cost is the union itself); lower the tessellation tolerance (spec-pinned at 0.01 mm and changes the mesh); union fewer holes per bin (changes the geometry) | release probe: 60 composed cylinders 2.5 ms vs 92 ms `Add`; same num_tri 9 120, same bounds, same volume to 1e-6 |
| 2 | Compose the base units into one "deck" and union the wall onto it, rather than composing every shell part | composing base units + wall together (**wrong**: the wall overlaps the units, `compose` requires disjoint parts); keeping one `batch_boolean` over 16 parts (the measured 56 ms) | release probe: composed deck + wall union 38.9 ms vs 55.5 ms `build_shell`, same num_tri 7 076, same volume to 1e-6 |
| 3 | `build_bin` composes the cutters only when every pair is disjoint, else keeps `batch_boolean(Add)` | always compose (a chamfer bevel and its pocket share a face; composing them gives a non-manifold result); always boolean (the measured cost) | `build_bin` candidate: 30.1 ms vs 185.4 ms baseline; tris 17 004 both, vol 713336.5848 both, watertight both, status `NoError` |
| 4 | The equality is pinned by tests on volume, triangle count and watertightness for a bin with magnets; the speed is recorded as a measured number, not asserted as a threshold | asserting a wall-clock budget in CI (flaky on shared runners) | tests in `backend/crates/geom/src/shell.rs` (see tasks); timing row in Evidence only |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Magnet union is the hot spot | release probe, 3×5×4 magnets+lip | `make_magnet_holes` 92.2 ms of 185.4 ms total; 60 holes, 9 120 tris |
| Compose is equivalent | release probe | compose 2.53 ms, 9 120 tris, vol equal to 1e-6, bounds equal |
| Candidate is identical | release probe | CAND 30.1 ms; tris 17 004; vol diff 0.000000; watertight true |
