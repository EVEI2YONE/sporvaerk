# Design — r97-tool-margin-name

## The rename

| before | after | where |
| --- | --- | --- |
| Padding (slider label) | **Tool margin** | Cutout group |
| `id` / `data-testid` `padding` | `tool-margin` | BinStep |
| `PARAM_HINTS.padding` | `PARAM_HINTS.tool_margin` | drawer.ts |
| `· padding N mm` | `· tool margin N mm` | cutoutSummary |
| `· margin N mm` | `· outer margin N mm` | dimensionsSummary (so the two margins read apart) |

The API and store field stays `padding`: renaming it is a `bins` column migration and ~200
references across code, tests and specs — a change of its own.

## Review of the other parametric names

| UI label | field | verdict |
| --- | --- | --- |
| Height units (u) | `height_units` | keep — the Gridfinity unit, 7 mm |
| Outer margin (mm) | `margin_mm` | keep — now named "outer margin" in the summary too |
| Cutout depth (mm) | `cutout_depth` | keep — the group is **Cutout** and the field is `cutout_depth`; renaming the label alone would split it from both |
| Top chamfer (mm) | `cutout_chamfer` | keep — reads as the pocket's top edge, which is what it is |
| Clearance (mm) | `clearance` | keep — the hint says "space added around every tool outline"; the field matches |
| Tool margin (mm) | `padding` | **renamed** |
| Stacking lip | `stacking_lip` | keep |
| Magnets | `magnets` | keep |
| Turn | (tool turn) | keep |
| Finger channels / Finger holes | `channels` / `finger_holes` | keep — both are finger cutouts, the names say which is which |
| Shape, Width, Height, Depth (channel and hole rows) | `shape`, `width`, `height`, `depth_override` | keep — the same four words in both rows |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | Cutout group read "Padding", summary `· padding 5 mm`, dimensions summary `· margin 5 mm` |
| After | see tasks.md | |
