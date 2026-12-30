# Design — r100-alignment-guide-line

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | The guide is painted last, over the pockets and channels | keeping it under them (what r99 did: invisible over the fills) | the guide block is the last element before `</svg>` |
| 2 | A 6 px 0.22-alpha glow under a 1.25 px dashed opaque line | a single 1 px line (r99) | computed stroke-width 1.25 and 6, dash `7 4` |
| 3 | Shift pushes the locked axis line into the same guide list | a separate Shift marker | a Shift drag draws one line at the fixed coordinate |
| 4 | Lines span the bin interior | a line only between the two aligned objects | the line runs from `inner.min` to `inner.max` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | r99 | one 1 px line under the pockets, invisible over the fills |
| After | see tasks.md | |
