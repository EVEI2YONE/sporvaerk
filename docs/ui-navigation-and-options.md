# UI asks: back navigation and per-element options

Recorded on request, 2026-12-27, so the two asks survive the session that raised them. Item 1
(back navigation) is built — r47, header **← Back** plus the **Home · Trace · Bin** stops; the
audit below is kept as the record of what it replaced. Item 2 (options for UI elements) is still
unbuilt and still waits on the missing half of the message.

## The ask, as received

> I have 2 things I want written for persistency sake: Intuitive navigation and options for UI
> elements. Currently there is no intuitive way to navigate away from a view back to the
> previous one. I currently have to click the logo/branding i…

The message arrived cut off there — the desktop quoted it truncated and the session store holds
no fuller copy. The remainder, which includes the explanation of the second item, was never
received; §2 records what is on record and names what is missing.

## 1. Intuitive navigation

**Stated:** there is no intuitive way away from a view back to the previous one; the logo is
the way out.

**What the app does today** — audited at `206db95`, `ui/src/App.svelte`:

| View | Ways out | Where |
| --- | --- | --- |
| Home (no photo in play) | none — no header is rendered | `App.svelte:284` |
| Trace | header brand only | `:294` → `goHome()` |
| Bin & 3D | header brand, `Home`, `← Back to trace` (only while a photo is in play) | `:294`, `:324`, `:326` |

- The brand is the only way out of the trace view, and `goHome()` (`:100`) sets `uploaded =
  null`: leaving that way **discards the photo in play**. The bin view's `Home` button calls
  the same function, so it discards it too; only `← Back to trace` keeps it.
- `← Back to trace` sits inside `{#if uploaded}` (`:325`), so a bin opened from the library
  with no photo has no control that returns to the view it came from.
- `step` is local state (`:32`, `:39`). Nothing writes browser history — no `pushState`, no
  `popstate` — so the browser's Back button leaves the app instead of walking the views back.
- No key is bound to navigation: nothing handles `Escape` or `Alt+←`.

**The live spec currently prescribes the minimum.** Two requirements in
`openspec/specs/ui/spec.md`:

- "The pages around the workbench stay reachable without the step bar" (`:585`) — the header
  brand returns to the home library and the bin view offers a return to the trace while a photo
  is in play. That is exactly the degree of navigation the app has.
- "The trace view is one workbench page" (`:543`) — the trace view MUST have "no step bar, no
  Back/Next controls and no step heading", and its scenario requires that **no Back or Next
  button exists**. A Back control on the trace view, or a stepper on it, contradicts that
  requirement as written, so navigation work has to modify it rather than only add to it.

**Open design questions for the navigation round** (left open on purpose):

- Where the way back lives — a header stepper, a Back control on each view, or both — given
  that `:543` forbids a step bar on the trace view today.
- What "back" means when they differ: the previous view, a fixed parent (bin → trace → home),
  or browser history — e.g. Home → library tool → bin has no trace stop to go back to.
- What happens to the photo in play on the way home: today `goHome` drops it. Keep dropping,
  ask first, or keep it until the next upload?

## 2. Options for UI elements

**Stated:** "options for UI elements" — nothing further; the sentence was cut before the
explanation. One concrete piece arrived later: a per-card trash action on the tool library
(built as r48, reading A: per-element actions, soft delete with a trash panel). To write this as a requirement it needs the rest of it: which elements, what
options, where they are set (per element, per view, or global), and whether they persist per
device or are stored with the tool or bin.

## Where these get picked up

- Navigation is the smaller, visible item and could be the next round; the UI spec delta it
  needs modifies the two requirements named above.
- Options waits on §2 being completed.
- Browser proofs drive the app through `data-testid` hooks and synthetic pointer events, so
  every new navigation control and every new option needs a stable test id in the same change.
