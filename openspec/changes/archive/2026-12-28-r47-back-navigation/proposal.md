# r47 — back navigation on every view

## Why

r47 answers item 1 of the recorded asks (`docs/ui-navigation-and-options.md`): there was no
intuitive way away from a view. The header brand was the only exit from the trace workbench
and it discarded the photo in play; the bin view's only other exits were the brand and a
`← Back to trace` that existed only while a photo was in play, so a bin opened from the
library was a dead end. The user approved a single `← Back` plus a `Home · Trace · Bin` stop
indicator, on the view they came from.

## What Changes

- `ui/src/lib/nav.ts` — pure navigation: `pushTrail` (home is the root: going there clears the
  trail), `backFrom`, `backTargetFor` (the last view left behind, else home; null only on
  home), `backLabel`, `stopLabel`, `viewStops` (home has none; the trace view offers home and
  trace, plus bin when a tool is selected; the bin view offers trace only while a photo is in
  play).
- `App.svelte` — a `trail` state pushed by one `navigate(to)`; the header carries **← Back**
  (`data-testid="nav-back"`, labelled with where it goes) and the **Home · Trace · Bin** stops
  (`nav-stop-{home|trace|bin}`, the current one `aria-current="page"`). The bin aside loses
  its old `Home` / `← Back to trace` buttons — one navigation idiom. Navigating no longer
  discards the photo: the brand goes home keeping `uploaded`, and `HomeStep` shows
  `← Return to the trace in play` (`resume-trace`) while one is in play.
- Spec: MODIFIED the two requirements that fixed the old minimum (each keeps its scenario
  names); ADDED "Every view offers a way back" and "Navigation keeps the trace in play".

## Out of scope

- Browser history integration (`pushState`/`popstate`): the browser Back button still leaves
  the app. KISS this round.
- Keyboard back (`Alt+←`): `Esc` is the point editor's key; no global binding.
- Item 2 of the ask ("options for UI elements") — the sentence was cut before the
  explanation; it still waits on it.
