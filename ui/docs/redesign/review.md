# Workflow review and layout passes

Branch `fixes` at `999328c`. Findings come from reading `ui/src` (the app itself was not run:
that needs the project's packages). The renders are drawings in `layouts.html`, built on the
app's own `app.css` tokens. `features.csv` is the feature list they are checked against.

## The workflow today

Library (upload) → Scale → Trace → Outline → Bin and 3D → Depth profile. Three views hold those
six stages: home, trace (scale, trace, outline) and bin (bin, 3D, depth profile).

![Today's screens](renders/pass0.png)

**Worth keeping:** paper corners found for you, the trace starts when the scale is confirmed,
point edits autosave, the bin rebuilds as you type, trash can be restored, keyboard editing,
several tools in one bin.

## Review 1: today's screens

Lost work or wrong output:

| # | What happens | Where | Features |
| --- | --- | --- | --- |
| R1 | Moving smoothing, ticking symmetry or "Trace again" drops hand-edited points and undo, with no warning | `TraceStep.svelte`, the traced `$effect` | F27 F31 F32 |
| R2 | "Generate bin →" stays enabled while the tool is being made, so a double click can make two tools | `TraceStep.generateNow`, `App.createFromOutline` | F41 |
| R3 | If that step fails you land on Bin, but the error only shows on the library; you may be looking at another tool's bin | `App.createFromOutline` | F41 |
| R4 | Caliper length is pre-filled with 100 and the handles pre-placed: one press applies a made-up scale | `TraceStep`, `refLength` | F18 F21 |
| R5 | Saving a depth profile or typed points does not rebuild the bin on screen, so Download gives the old solid | `BinStep`, `$effect` keyed on the tool id | F57 F58 F60 |
| R6 | "New bin", and removing the last tool on the layout, delete the saved bin with no confirm or undo | `BinStep.newBin`, `removePlaced` | F50 F52 |
| R7 | "Reset" seems to do nothing once autosave has run (0.4 s), yet clears undo | `TraceStep.resetEdit` | F38 F40 |

Harder than it needs to be:

| # | What happens | Features |
| --- | --- | --- |
| R8 | Three ways to move (brand, Back, stops) and two headers; the stops do not show Scale or Outline | F01–F04 |
| R9 | Scale, Trace and Outline are three folding panels, each with its own main button | F21 F26 F27 |
| R10 | Download STL, the point of the whole flow, is a small link in the middle of the page | F57 |
| R11 | "Generate bin" on the Bin screen repeats what live rebuild already does | F47 |
| R12 | Tools are named "tool N"; renaming means going back to the library | F10 |
| R13 | "No thickness" shows on cards and panels, and no screen can set it (the API takes it at creation) | F08 |
| R14 | A saved tool's outline can only be changed as raw numbers | F33 F58 |
| R15 | The upload card looks clickable but only the button is; a dropped non-image is ignored silently | F05 F06 |
| R16 | Inside words: BiRefNet V2, mm/px, mm³ and triangles, "u thickness", height "units" | F22 F26 F42 F56 F60 |
| R17 | The API takes a fit gap (clearance) around each tool; no screen offers it | new |
| R18 | Expert panels (depth profile, raw points) sit open beside everyday settings | F58 F60 |

## Pass 1: one step bar, one panel, one main button

Answers Review 1's structural findings. Open `layouts.html?pass=1`.

- **R8:** one header everywhere with Photo · Size · Outline · Bin. It replaces Back and the stops.
- **R9, R11:** each step has one panel and one main button. "Generate bin" is gone; the bin already rebuilds as you type.
- **R10:** Download STL is the Bin step's main button.
- **R12, R13:** Name and an optional thickness are asked on the Outline step.
- **R18:** depth profile and raw points fold under "Advanced".
- Left for later: everything about losing work (R1–R7), R14–R17.

![Pass 1](renders/pass1.png)
