# Design — r102-bin-labels-api-ui

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Labels travel as JSON on the bin row (`bins.labels`) | a join table | store test: save a bin with a label, read it back |
| 2 | The store keeps labels as JSON values; the API types them as `Label` | a geom dependency in the store | api 111 tests pass, store 31 pass |
| 3 | The plane draws labels as SVG `<text>` in the bin font stack at the label's size and rotation | rendering the real glyph outlines (needs a font pipeline in TS) | built bundle, svelte-check 0/0 |
| 4 | Label drag reuses `alignLines`/`alignSnap`/`alignTargets` | a second snapping path | same 3 mm window and guide lines as tools |
| 5 | Labels join the alignment targets | labels snapping only to tools | dragging a tool lines it up with a label's centre |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI | `pnpm check`, `pnpm test`, `pnpm build` | 0/0, 334 tests, built |
