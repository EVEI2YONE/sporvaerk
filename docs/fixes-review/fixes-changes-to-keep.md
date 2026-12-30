# Changes from `fixes` to keep

## Summary
- **Most important:** leave room for the fit clearance when a bin is sized. Today pockets can be
  cut too tight.
- **Ready to copy over:** 4 small fixes.
- **Worth redoing on the new code:** 5 fixes and 10 screen improvements.
- **Your call:** 3 items.
- **Not checked:** nothing was built or tested. These come from reading the code.

## 1. Ready to copy over
Git can apply these four together with no clashes. That does not prove they work.

### Bin cutting
- **Keep bevels inside the walls.** A bevel on a pocket or finger hole can cross the outer margin,
  and the wall when the margin is small. (`1b5b411`)
- **Cut stepped depths right to the pocket ends.** Only matters for tools that already have a
  saved thickness profile. (`bb48d36`)

### Photo and tracing
- **Say when no paper is found.** A white background can still be read as a sheet. Only tried on
  an artificial white picture. (`6d7d704`)

### 3D view
- **Re-frame the model when its size changes.** The camera is only set once. (`6a6e921`)

## 2. Keep, but write again on the new code

### Fit and size (in order of importance)
1. **Count the fit clearance when sizing a bin for one tool.** A 31 mm wide tool gets a pocket
   cut 0.75 mm short on each side (worked out from the code, not run). Sizing a board of placed
   tools already counts it; an earlier version of this note said otherwise. (`1eb2e37`)
2. **Refuse bins too low to hold a tool.** The height slider allows 1 unit, which leaves a pocket
   0.25 mm deep. Start it at 2. (`fca5a5d`)
3. **Refuse impossible sizes.** Very large grids, odd magnet, notch or channel sizes and negative
   clearance can still get through in places. Square cuts are also measured wrongly.
   (`c1aa980`, `41720d3`)
4. **Reject letters in the bevel box.** Small: the slider covers most of it. (`e999cb5`)

### Photo and tracing
- **Space outline points evenly,** so they are easier to drag. This clashes with the newer
  outline straightening. Not tried on real photo results. (`999328c`, first half)

### Not losing your work
- **Ask before a redraw drops your point edits.** Today they vanish without warning.
- **Make "Back to traced" work.** Today Reset does nothing once your edits have auto-saved.
- **Allow undo after removing the last tool.** Today the saved bin is deleted for good.
- **Stop a double click making two tools.**
- **Show errors where you are,** with a Try again button. Today they show only on the home page.

### Screens and wording
- **Start the measured length empty.** It is filled in with 100, so one press sets a wrong scale.
- **Make the whole upload card clickable,** and say why a wrong file is refused.
- **Edit a saved outline by dragging points.** Today you can only turn or straighten it.
- **Use plain words.** "BiRefNet V2", "pts" and "u" are still on screen.
- **Make faint text easier to read.** Dim text and white-on-blue buttons are hard to see.

## 3. Your call
- **Update the bin as soon as a setting changes.** (`4c7ac2d`) Today height, depth, bevel,
  clearance, padding, lip and magnets wait for "Generate bin", and Download keeps the old file.
  The written spec expects the button. I would still change it.
- **Outline dragging.** The text editor for outline points was removed because nobody would type
  points. Dragging them is different, but check that you want it.
- **The four-step bar (Photo, Size, Outline, Bin).** The biggest part of the redesign. I would
  leave it out: the new code kept Back and added foam and tray screens the bar does not cover.

## 4. Leave out

### Already handled another way
- Saying when your depth was changed: the depth slider now stops at the limit. (`f505c80`)
- Fixing leftover 3D edge lines: fixed separately. (`999328c`, second half)
- Asking before "New bin": you can now undo it.
- Height buttons for 21, 28 and 42 mm: there is a slider.

### No longer applies
- Two thickness profile fixes: that editor was removed. (`8944479`, `9078f3c`)
- Snug, Normal and Loose buttons: the owner had similar buttons removed.
- The redesign drawings and feature list: they show the old screens. They stay on `fixes`.

## Still to check
- Phone screens and touch on `rust-foundation`.
- Whether the bin size line and the "what next" step after download fit the new bin screen.
