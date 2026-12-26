# r35 — node colours and midpoint suggestions

## Why

The point editor drew every vertex yellow (`#ffb74d`, selected `#ffd38a`), so a node looked
like a warning and competed with the photo. The Python editor instead marks every edge midpoint
with a small green dot: a suggestion that a point can be created there. The owner wants that
system, with nodes that never fight the image: red = removable, green = creatable, neutral for
the rest.

## What Changes

- `ui/src/app.css`: five node tokens — `--node`, `--node-edge`, `--node-create` (`#22c55e`),
  `--node-remove` (`#ef4444`), `--node-selected` — so the node colours are theme-level, not
  literals in a component.
- `ui/src/lib/edit.ts`: `midpoints(points)` — one midpoint per edge of the closed ring, pure
  and unit-tested.
- `TraceStep.svelte`: existing vertices are neutral slate with a light ring and no longer
  yellow; Remove mode turns them red; Add mode draws one smaller green dot at every edge
  midpoint (aria-hidden, `pointer-events: none`, `outline-midpoint-N`); the hint names the
  green dot; the caliper reference handle loses its orange fill for the neutral node tokens.
- Spec delta: "A point is added on the nearest edge" gains the suggestion-dot rules and three
  scenarios (dots appear, a dot inserts at the midpoint, colour signals); "The trace step
  offers an outline point editor" keeps its text and its six scenarios.

## Out of scope

- Adding a point by clicking anywhere (the dot is a suggestion, the click rule is unchanged).
- The candidate ring stroke colours (`#7ab8ff` / `#ffb74d`) — the picked/unpicked traces, not
  the nodes.
- Snap-to-grid or cutout tools from Tracefinity.
