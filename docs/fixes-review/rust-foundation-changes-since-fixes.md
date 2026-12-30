# Changes on `rust-foundation` since `fixes` was branched

## Summary
- **A lot of new work:** 113 commits in three days (2026-12-28 to 2026-12-30).
- **Mostly the bin screen:** new settings drawer, 2D view tools, channels and finger holes, undo.
- **Bins can come out larger** because of a new 5 mm outer margin.
- **New:** drawer foam sheets and tray files.
- **Removed:** half-size grids and the hand-typed outline and thickness editors.
- **None of the `fixes` work is in it.**

## Editing a bin

### Settings panel
- Settings moved into a side drawer with sliders, switches and `?` help. (r52, r73, r75, r77)
- New padding setting. (r74)
- Preset clearance buttons removed at the owner's request. (r77)
- The bin screen now fits on one screen. (r76)

### 2D view
- New toolbar with keyboard shortcuts. (r79)
- Zoom and pan. (r86)
- Tools turn to any angle and snap near quarter turns. (r84, r85)
- Buttons to reset or remove an item. (r78, r87, r88)
- Thinner outlines and clearer cursors. (r66, r80 to r82)

### Finger holes and channels
- Finger holes can be added and edited. A new notch looks for a dip in the outline. (r60, r63, r68)
- Channels are saved, can be shaped, sized and dragged, and sit above tools. (r61, r64, r67, r69)

### Not losing your work
- Undo and redo, including after "New bin". (r62, r65)

## Bin size and shape
- Half-size grids and partial bins removed. (r72)
- New outer margin, 5 mm by default, that pockets stay inside. (r89)
- The 2D view shows the pocket as it will really be cut. (r90)

## Photo and outlines
- A traced tool is turned so it sits straight. (r50)
- A saved tool can be turned or straightened. (r83)

## 3D view and speed
- Leftover edge lines and a 13 second freeze fixed. (r51, r53)
- Bins build faster and tool lists load with fewer queries. Timings are the author's. (r54 to r59)

## New outputs
- Cut sheet for drawer foam. (r70)
- Gridfinity tray and its foam. These replace the last Python tools. (r71)

## Removed
- The boxes for typing thickness measurements and outline points. A saved profile can still be
  read, not edited. (r91)

## Paperwork
- RealityScan scanning is dropped from this release, and the docs now match the new app.

## About these notes
- Taken from the change records in `openspec/changes/archive/` and the code. Nothing was run.
- Range: `c836f64` to `243904c`, 283 files.
- The branch named `main` holds the older app and is not compared here.
