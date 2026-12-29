# Design — r59-lip-union-order

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Unite the wall with the lip ring **first** (172-triangle wall against a 732-triangle lip ring), then unite that upper body onto the composed deck once | current order: deck ∪ wall, then lip ring into the 16k body | release probe 3×5×4 magnets+lip: current 33.7–39.2 ms, wall∪lip-first 27.7–29.5 ms; both 17 004 tris, volume 713336.584824, symmetric difference zero both ways |
| 2 | Keep `add_lip_features` (delegating to `lip_ring`) as the old-order oracle in the test | deleting it (the test then has nothing to compare against) | the new test calls it as the oracle and asserts zero symmetric difference |
| 3 | Do NOT restructure the wall and lip into one tall extrusion | one tall extrusion + notch clipped to z ≥ wall top: 27.3–27.7 ms (0.5 ms faster) but 16 916 triangles — the mesh changes, which the standing rule forbids | probe: same volume 713336.584824 but tris 16916 ≠ 17004 |
| 4 | A notch cut on the tall wall without the clip is wrong: the notch lies inside the wall below the wall top (vol 617 815 vs 713 336) | clipped tall extrusion | probe 5: V2 volume 617815.425157 ≠ 713336.584824 |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Phase probe after r58 | release probe | union(deck,wall) 11.2–11.8; notch build 3.9–4.1; lip_solid−notch 1.3–1.4; body+lipring 8.5–9.4 ms |
| Variants | release probe | current 33.7–39.2; wall∪lip-first **27.7–29.5**; tall-clipped 27.3–27.7 (tris 16916, rejected); unclipped 617 815 (rejected) |
| Identity | symmetric-difference probe | v1−v4 tris=0 vol=0.000000000; v4−v1 tris=0 vol=0.000000000; both 17004 tris / 713336.584824 |
