# r102-bin-labels-api-ui: labels through the API, the store and the UI

## Why

r101 built labels into the geometry; nothing carried them from the UI to the STL.

## What Changes

- API: `LayoutRequest.labels` and `BinBody.labels` map into the bin build and the draft.
- Store: migration 16 adds `bins.labels`; create/replace/read round-trip it.
- UI: `Label` type; board state, `binBody` and `sameBoard`; a Labels group in the drawer; the
  plane draws labels and drags them with Shift axis lock and Ctrl alignment snap, and labels
  are alignment targets.

## Out of scope

- A rotate handle on the plane for labels (rotation is a field in the row).
