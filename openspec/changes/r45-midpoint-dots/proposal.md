# r45 — restore the edge midpoint suggestion dots

## Why

r44 removed the green midpoint suggestion dots when it merged Move and Add point into one Edit
mode. That removal was not asked for: the request was to combine the two modes, and the dots are
a feature of outline editing, not a side effect of Add mode. r44 also recorded the removal as a
design decision, which made an unrequested deletion look intentional. This change puts the dots
back, unchanged from r43, and makes them a real insert target now that Add mode no longer exists.

r44's archive is left untouched: the record of that change stands as it happened.

## What Changes

- `midpoints()` returns (with its two tests), the `--node-create` token returns, and the
  `.edit-point.midpoint` dots are drawn again whenever the editor is in Edit mode — one per edge
  midpoint, 0.62 × the vertex radius, `pointer-events: none`, `data-testid=outline-midpoint-{k}`.
  Remove mode draws none, as before.
- `pressTarget` gains a midpoint target: a press within 8 CSS px of an edge midpoint inserts
  exactly at that midpoint and drags it in the same gesture. When a vertex and a dot are both
  in reach the nearer one wins, so a vertex press still moves the point. At fit zoom most dot
  centres sit inside the 16 px vertex reach (37 of 49 on a 49-point ring), so without this the
  dots would have been decoration only.
- A press elsewhere on the ring still inserts at the closest point; a press away from it still
  pans; Remove still cuts only on a vertex press.

## Out of scope

- Any density rule, hover-only dot, or dot-size change — the dots are restored as they were.
- The old `.edit-point.add` rule: it kept presses off vertices in Add mode, and Edit mode needs
  the vertices live, so it does not come back.
