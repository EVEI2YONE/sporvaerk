# Changes on the `fixes` branch

## Summary
- **23 commits** on top of an older copy of `rust-foundation`.
- **Fixes** for wrong sizes, wrong cuts and lost settings.
- **Easier outlines:** evenly spaced points.
- **A redesign** of the screens, first drawn and then built.

## Fit and size
- Bin sizing counts the fit clearance. (`1eb2e37`)
- Bins too low to hold a tool are refused. (`fca5a5d`)
- Impossible grid, magnet and notch sizes are refused. (`c1aa980`, `41720d3`)
- Square cuts are measured as they are cut. (`41720d3`)
- The bevel box refuses letters and negative numbers. (`e999cb5`)

## Bin cutting
- Bevels stay inside the walls. (`1b5b411`)
- Stepped depths reach the pocket ends. (`bb48d36`)

## Bin screen
- The bin updates when a setting changes. (`4c7ac2d`)
- The screen says when your depth was changed. (`f505c80`)
- The 3D view re-frames when the size changes. (`6a6e921`)
- 3D edge lines update with the model. (`999328c`)

## Photo and outlines
- A white background is no longer read as paper, and the screen says so. (`6d7d704`)
- Traced outlines have evenly spaced points, 1 to 15 mm apart. (`999328c`)

## Thickness profile
- An empty box clears a saved profile. (`8944479`)
- The profile's angle is saved and reloaded. (`9078f3c`)

## Screen redesign
Six commits of review notes and drawings, then three rounds of building (`98fb4f8` to `ccf41b1`).

### Layout
- A Photo, Size, Outline, Bin step bar with one main button on each step.
- Name and thickness asked on the Outline step.

### Not losing your work
- Asks before dropping edits or a bin.
- Errors stay on screen.
- Saved outlines can be edited by dragging points.

### Screens and wording
- Plain words, height buttons and a Snug, Normal or Loose fit.
- Better upload card, phone layout and contrast.

## How it was tested at the time
- **Passed:** 178 screen tests and 188 server tests, and the app was driven in a browser.
- **Stand-in used:** a simple brightness rule instead of the real tracing model.
- **Not tried:** the real model, a real phone, other browsers, the project's full Nix check.
