# Workflow review and layout passes

Branch `fixes` at `999328c`. Findings come from reading `ui/src` (phases 1–6; the app is run from
"Building it" on). The renders are drawings in `layouts.html`, built on the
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

## Review 2: pass 1

Pass 1 is calmer, but drawing it showed what it still gets wrong, and what it broke.

- **New in pass 1:** the step bar offers Size and Outline for a tool opened from the library, which has no photo to go back to.
- **R1:** nothing warns that smoothing or symmetry will drop point edits.
- **R2, R3, R5:** no working, updating or failed state anywhere.
- **R6:** "New bin" sits beside everyday buttons and ✕ removes a tool at once.
- **R4, R7:** the measured length is still pre-filled; "Reset" still does not say what it goes back to.
- **R14, R15:** still open. On cards, "Trash" weighs as much as "Open".

## Pass 2: nothing is lost without saying so

Open `layouts.html?pass=2`. New ids N02–N08 are rows added to `features.csv`.

| Review 2 point | Change | Needs |
| --- | --- | --- |
| R1 | Redraw asks first: keep my edits, or redraw | UI only |
| R2 | "Making the bin…" locks the button | UI only |
| R3 | The error stays on the step, with "Try again" | UI only |
| R4 | Length starts empty; the button waits for it | UI only |
| R5 | "Updating the bin…"; Download waits for the current solid | UI only |
| R6 | New bin moves under "⋯"; trash, remove and new bin offer Undo | UI only (delete after the Undo time) |
| R7 | "Back to traced" returns to the first traced ring | UI only (keep that ring) |
| R14 | "Edit outline" on the Bin step, drawn without the photo | UI only (`POST /api/tools/{id}/outline` exists) |
| R15 | The whole card opens the picker; a wrong file says why | UI only |

![Pass 2](renders/pass2.png)

## Review 3: pass 2

- The working and failed states were drawn on one screen and contradict each other.
- The Bin panel is one long flat list: Download sits among layout buttons, and Fit grid, Snap and New bin are far from the layout they act on.
- The step bar still offers Size for a tool that has no photo.
- **R16:** "height units", "chamfer", "lip", "BiRefNet V2", "mm/px" and "24 pts · no thickness" remain.
- **R17:** still no way to set how loose the tool sits.
- Nothing says what to do after downloading, and nothing shows a phone-width screen.

## Pass 3: plain words and one place for each thing

Open `layouts.html?pass=3`.

| Review 3 point | Change | Needs |
| --- | --- | --- |
| Two states | Working and failed are separate screens | — |
| Long panel | Grouped as tool, Size, Finish, then Download; layout buttons sit over the layout | UI only |
| Dead end | Size is greyed once you are on a bin | UI only |
| R16 | Height in mm, "How deep the tool sits", "Soften the top edge", "Stackable", "Best quality" | UI only |
| R17 (N09) | Fit: Snug / Normal / Loose (0.5 / 1 / 1.5 mm, proposed values) | UI only (`clearance` is already sent and stored; the UI must also reload it) |
| N10 | After download: add a tool to this bin, or photograph another | UI only |
| N11 | Phone: one column, main button at the bottom | UI only |

![Pass 3](renders/pass3.png)

## Final check of pass 3

- `features.csv`: all 73 rows are on a pass 3 screen. "replaced" means another control does the job (Back, the stops, "Generate bin", the tool sidebar). This checks that a feature is drawn, not that it works.
- Every Review 1 finding (R1–R18) has an answer in passes 1–3. R13 only partly: thickness can be set when a tool is made, and changing it later needs a new API route.
- Contrast: today's dim text is 3.0:1 on panels and white on the blue button is 3.0:1, both under the 4.5:1 guide for small text. Pass 3 uses the muted grey and dark button text.
- Corrected in this phase: the drawings said a 4-unit bin caps depth at 18.25 mm; the code gives 21.25 mm.

Still open:

- At the end of phase 6 these were drawings; "Building it" below changes `ui/src`.
- Moving tools on a phone is not designed.
- On a short window Download should stay pinned in view.
- A saved bin's fit gap has to be reloaded with it (`BinStep.adopt` skips it today).
- The API has finger holes and channels; no screen offers them, today or here.

To redraw the images: `xvfb-run -a python3 render.py 0 1 2 3`.

## Building it, pass by pass

Each pass is applied to `ui/src`, type-checked, unit-tested, driven in the running app and
checked against `features.csv` (columns `app_before`, `app_pass1`…). The app ran with its real
backend, with a brightness threshold standing in for the trace model, so trace quality was not
tested.

### Today's app, run

- Confirmed: R1 (an edit is gone after smoothing, no warning), R2 (a double click stored two
  "tool 1"), R5 (bin unchanged after saving a profile), R6 (New bin deleted it at once), R7
  (Reset changed nothing after autosave).
- **New, R19:** saving a depth profile wipes the "Pocket depths" line it has just received (F62).

### Pass 1 in the app

Built: the step bar on every view (Back, stops and the home bar are gone), one main button per
canvas, name and thickness on the Outline step, rename on Bin, Download STL as a button, depth
profile under Advanced, no "Generate bin" once a bin is on the board.

Checked: 0 type errors, 178 unit tests pass (12 fewer: the Back and stops tests left with that
code), 61 of 62 base features present or replaced (F62, as before). Specs and docs that
described Back and the stops are updated.

Review of it:

- The drawing's "In this bin" list was not built; the tool sidebar stays.
- A thickness silently replaces Cutout depth for that tool, so the Bin step now says so.
- At 420 px wide the page scrolls sideways by 140 px (pass 3).
- R1–R7 and R19 are all still there: pass 2.

### Pass 2 in the app

Built: a question before anything redraws over your point edits (R1); "Back to traced" restores
the first ring and can be undone (R7); Generate locks while working (R2); a failed tool or bin
says so where you are, with "Try again" (R3); caliper length starts empty (R4); the bin rebuilds
after a profile or outline save and Download waits (R5); New bin and removing the last tool ask
first (R6); a canvas to edit a saved tool's outline (R14); the whole upload card opens the picker
and a non-picture is named (R15); "Pocket depths" stays on screen (R19).

Not as drawn: the browser's own yes/no question stands in for the drawn inline warning and for
Undo after "New bin" (N05). Trash already restores, so it got no Undo.

Checked: 0 type errors, 178 unit tests pass, all 62 base features present or replaced. Each fix
above was driven in the running app (a refused and an accepted redraw, a double click, a forced
500 on each request, a dragged and saved point). The first drag test found the new canvas lost
the pointer outside its edge; fixed before this commit.

Review of it (pass 3): the words are still the developer's ("Height units", "chamfer", "BiRefNet
V2", mm³ and triangles); no way to set the fit gap; the dim text and white-on-blue buttons are
3:1; at phone width the page scrolls sideways.

### Pass 3 in the app

Built: plain words ("Best quality", "How deep tools sit", "Soften the top edge", "stackable",
"magnet holes"); 21 / 28 / 42 mm height buttons; fit gap Snug / Normal / Loose, stored and
reloaded with the bin (R17); layout buttons beside the layout; the bin's footprint in mm, with
volume and triangles on hover; a next step after download; cards without "pts" and "no
thickness"; phone width without sideways scrolling and a sticky main button; dim text and main
buttons above 4.5:1.

Not as drawn: "Size" stays open from the Bin step, since it now works from there. The mm/px
figure stays in the Scale section's summary, because the spec asks for it.

Checked: 0 type errors, 178 UI and 188 backend tests pass, all 62 base features present or
replaced, the pass 2 checks rerun and pass, no sideways scroll at 447 px on all four views, a
second tool added to a bin.

## Review after pass 3 (open)

- Turn and remove on the layout are still two small circles; the drawn labelled buttons and
  "In this bin" list were not built.
- Removing a tool or a bin asks first; there is no Undo.
- A tool's thickness can be set only when it is made (needs an API route to change).
- On a phone the tool list sits above the bin and will grow long with many tools.
- Not tested: the real trace models, touch on a real phone, any browser but WebKit, and
  `nix flake check` (no Nix here).
