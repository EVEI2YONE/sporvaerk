# Design — r75-drawer-readability

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Type tokens in px in app.css: `--text-xs` 12, `--text-sm` 13, `--text-md` 14; the drawer's rules read them; the root stays 13 px | raising the root font (moves every step's layout) | browser: the smallest computed font size in the drawer is 12 px |
| 2 | Labels, summaries, chips, helper lines and buttons at 12 px; section names 14 px; body text and inputs 13 px | keeping rem fractions (the 9.36 px labels) | before/after computed sizes: field label 9.36 → 12, sec-val 9.36 → 12, chip 9.62 → 12, sec-name 13 → 14 |
| 3 | The section summary uses the UI font with `tabular-nums` instead of monospace | keeping monospace (dense at small sizes) | computed font-family of `.sec-val` is the UI font |
| 4 | One sentence per parameter in `PARAM_HINTS` (≤ 70 characters), shown as the label and input `title` | visible helper text per field (clutter); no hint (not informative) | unit test: every hint ≤ 70 chars, one full stop; browser: label `title` reads the hint |
| 5 | Group headings (`Finger channels`, `Thickness profile`, `Finger holes`) get a one-line `title`; the long inline explainers are trimmed | leaving the multi-clause inline text | `channels-summary` reads `no channels — a scoop across several pockets` |
| 6 | `--control-h` 1.9rem → 2.15rem and a notch more padding on chips, buttons and inputs | leaving 25 px controls beside 12 px text | controls ≥ 28 px tall in the browser |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser computed font sizes | 13 elements under 12 px (label 9.36, summary 9.36, chip 9.62) |
| After | browser computed font sizes | see tasks.md |
