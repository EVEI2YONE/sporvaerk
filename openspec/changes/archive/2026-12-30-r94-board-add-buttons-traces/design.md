# Design — r94-board-add-buttons-traces

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The same `ToolThumb` with `strokePx={1}` | a smaller relative stroke (sub-pixel at 20 px) | browser: `add-thumb svg path` stroke-width 1, non-scaling-stroke |
| 2 | 20 px square, inline-flex row so it sits on the text's centre line | block layout (the trace would sit above the label) | browser: add button height 26 px, thumb 20 px, text beside it |
| 3 | Only the add buttons change | restyling the whole Board row | the row's other buttons keep their text |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | add buttons read `+ Bahco Snipe Nose Plier` / `+ tool 5`, no svg inside |
| After | see tasks.md | |
