# r77-clearance-help-tip: the clearance chips go, and a "?" explains each parameter

## Why

The Cutout group's four clearance chips (Snug, Standard, Loose, Roomy) duplicated values the
Clearance slider already reaches and added four buttons to the drawer; the owner asked for
them to be removed. The owner also asked for the Python app's "?" help popup on the slider
to explain what clearance is for and how it works, with a short, precise description.

## What Changes

- `ui/src/components/HelpTip.svelte` (new): the legacy `HelpTip` ported to Svelte — a "?"
  button (`aria-label` `About <label>`, the `help` icon) with a `role="tooltip"` bubble that
  stays in the DOM and appears on hover or keyboard focus.
- `ui/src/components/SliderField.svelte`: the label row shows the HelpTip (the `title`
  attributes are gone).
- `ui/src/components/BinStep.svelte`: the clearance chips, `setClearance` and the chip CSS
  are removed; each switch shows the HelpTip beside its label, outside the `<label>`, so
  pressing it does not toggle the switch.
- `ui/src/lib/drawer.ts`: `CLEARANCE_PRESETS` and `activeClearancePreset` are removed;
  `PARAM_HINTS` are rewritten as short, precise explanations (≤ 120 characters).
- Specs: REMOVED `ui` "Clearance is a millimetre field with named preset chips"; MODIFIED
  `ui` "The drawer's text reads at 12 px or more" (the hint is the "?" tip); ADDED `ui` "A ?
  tip explains each drawer parameter".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The legacy app's chips on `main` and the legacy requirement in `tracefinity` (history).
- The other drawer groups' text.
