# workflow-redesign

## Why

The owner approved the redesign prototype (`ui/docs/redesign/prototype/`) and asked for it in
the app: an easier flow that keeps every setting, the main ones first and the rest under
Advanced.

## What Changes

- Stage 1: warm graphite palette with one orange accent, a light theme, and the view stops as
  a bottom bar on a phone.
- Stage 2: the library has Tools, Saved bins and Trash lists, newest first, a selection that
  makes a bin, tray or foam sheet, Undo after trashing, and a question before anything is
  deleted forever.

- Stage 3: the measured length starts empty, the trace model sits under Advanced, a name and a
  thickness can be typed before Generate bin, and redrawing an edited outline asks first.

- Stage 4: every bin setting rebuilds the bin as it changes; a grid size, finger-hole position,
  angle and corner, and a bin name can be typed; finer settings sit under Advanced; taking the
  last tool off the board can be undone.

- Stage 5: thickness stations are edited in the Tool group; foam and tray preview what will be
  cut, take finer settings under Advanced and drop old files when a setting changes; the tray
  takes a size in cells.

## Non-goals

- No setting is removed.
- No new backend route; where the prototype needs one, the screen is left as it is.
