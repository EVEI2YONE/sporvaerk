# r68-notch-search: the notch follows a dip in the traced outline

## Why

`+ Add notch` always posts a 44 × 26 mm stadium at the midpoint of the tool's long edge
(`holes.ts` `notchAtLongEdge`, the legacy M27 rule). Some traced outlines have a real
concavity where the finger goes — the plier's grip gap, a screwdriver's waist — and the
midpoint is then the wrong place. r60 recorded "notch search (finding a notch in a traced
outline automatically)" as out of scope for that change (D34).

**Narrowed from the first draft.** An "inward dip depth" probe on the three real traced
outlines fired on the tool's own taper (the jaw tip of the pliers, 40 mm deep) — a taper is
not a notch. The rule now demands the notch signature a concavity has: a **reflex run** on
the outline whose **two mouth endpoints sit on the long edge line** (within 1.5 mm), mouth no
wider than the notch (44 mm), and sagitta 5–26 mm (how far the run bellies in). Measured on
the three real outlines (`bahco-snipe`, `wera-26-RA`, `tool-5`): none qualifies — they have
no notch on the long edge — so the add button still puts the notch at the midpoint there.
A synthetic dented outline qualifies and the notch moves to the dent.

## What Changes

- `ui/src/lib/holes.ts`: `NOTCH_DIP_MIN_MM = 5`, `NOTCH_DIP_MAX_MM = 26`,
  `NOTCH_EDGE_TOL_MM = 1.5`; `notchDip(outline)` returns the deepest qualifying reflex run
  as `{ centre, sagitta, mouth, rotation } | null`; `notchFromOutline(outline)` places the
  44 × 26 mm stadium at that centre (rotation from the outline's long edge: 0 wide/square, 90
  tall), else falls back to `notchAtLongEdge`.
- `ui/src/components/BinStep.svelte`: `+ Add notch` posts `notchFromOutline(tool.outline)`.
- `ui/src/lib/holes.test.ts`: red-first tests for `notchDip` and `notchFromOutline`.
- Spec delta (ui): a new requirement `The notch follows a dip in the outline` with scenarios.
- `docs/manual-testing.md` §7: `+ Add notch` prefers a qualifying dip.

## Out of scope

- Sizing the notch to the dip (the notch stays the legacy 44 × 26 mm stadium).
- Dips wider than 44 mm or deeper than 26 mm (not a pinch notch shape).
- A notch marker drawn on the plane (not shown today; the hole row is the record).
- Searching the far edge or the short edges (the notch rule is the long edge).
