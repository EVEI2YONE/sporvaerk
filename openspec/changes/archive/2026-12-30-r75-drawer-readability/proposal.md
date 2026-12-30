# r75-drawer-readability: the drawer's text is readable and its labels say what they do

## Why

The drawer's type scale was built from fractions of the 13 px root: labels and summaries
rendered at 9.36 px, chips at 9.6 px, helper lines and section headings at ~10 px. Measured in
the browser, 13 drawer elements sat under 12 px. The owner asked for more readable text, and
for the labels to be more intuitive and informative without adding clutter.

## What Changes

- `ui/src/app.css`: a type scale in px — `--text-xs` 12 px, `--text-sm` 13 px, `--text-md`
  14 px — and a slightly taller control height (`--control-h` 2.15rem).
- `ui/src/components/BinStep.svelte` and `SliderField.svelte`: every drawer rule reads the
  scale; the smallest text is 12 px, section names are 14 px, body text 13 px; the Cutout
  summary drops monospace for the UI font with tabular numerals; chips, buttons and inputs get
  a notch more padding.
- `ui/src/lib/drawer.ts`: `PARAM_HINTS` — one sentence (≤ 70 characters) per parameter — used
  as the label and input `title`; helper lines trimmed to one short line; group headings gain
  a one-line `title`.
- Specs: ADDED `ui` requirement "The drawer's text reads at 12 px or more".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The root font size (stays 13 px) and the other steps' type.
- Any change to the summaries' wording or the drawer's layout.
