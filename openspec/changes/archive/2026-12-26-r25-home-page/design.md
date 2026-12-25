# Design - r25-home-page

## Decision: rebuild step 1 only — the Home page — in Tracefinity's shape

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | Home page = uploader (drop → auto scale → auto trace) + card library; later pages keep their components, restyled by the token set (taken) | — | live browser check: dropping the pliers photo on Home ends on the trace step with a 166-pt outline, having posted `/traces`, `/sheet`, `/trace` in order with no click |
| 2 | Restyle everything in one change | the owner asked to focus one page at a time and perfect it before moving on; a big-bang re-theme hides which page regressed | — |
| 3 | Keep the three-step wizard and only restyle its step 1 | the owner's complaint is the wizard shape itself ("less manual steps", "I enjoyed tracefinity"), not its colours | — |
| 4 | Auto-apply the sheet even when the detector found none (inset quad) | that is the `corner_source: none` bug we already recorded: an assumed quad reads as a wrong scale; no sheet → the trace step asks for corners | photo without a detected sheet stays on the trace step with no `/trace` call (unit test `uploadPath`) |
| 5 | Port Tracefinity's Tailwind theme wholesale | Tailwind classes are a restyle in every component; the repo has no CSS framework by decision (`ui/docs/design.md`): tokens + scoped CSS keeps the complexity budget for the editors | — |
| 6 | Reuse `ImageUploader.tsx` illustration verbatim | the SVG is 100 lines; a lighter 20-line scan animation carries the same idea and no dead code | — |

## The flow of one drop

`App.onfile(file)`:

1. `stage = reading`; `POST /api/traces` with the file bytes → `Uploaded { trace, paper, papers }`.
2. `uploadPath(res)` (`lib/home.ts`) decides: corners = `trace.corners` when `paper` is also
   present; `automatic = detected`. No corners/paper → open the trace step, `stage = idle`,
   done (user places corners or uses the caliper).
3. `stage = scale`; `POST /api/traces/{id}/sheet { corners, paper }` → the scaled session
   (0.1 mm/px for a sheet).
4. `stage = trace`; `runTrace(id, model)` → `POST /api/traces/{id}/trace { model, level, symmetrize }`,
   `picked = largestOutline(outlines)`.
5. `stage = done`, open the trace step, and clear the stage after a short beat so the pill
   reads `Done` before the trace screen replaces Home.

`runTrace` is the one trace call, shared with the trace step's own "Trace the tool" button,
so the auto path and the manual button cannot drift.

## The Home page

```
HomeStep.svelte
  header: mark, name, tag
  .uploader  (grid 300px 1fr)
    .art     inline SVG: paper sheet, pliers silhouette, scan bar (CSS animation, honours reduced motion via prefers-reduced-motion in the media query)
    .copy    h1, lead, 3 tips, actions (Upload photo | Add a tool by hand), stages strip, error
  ToolForm.svelte      (optional) name, thickness, sample outline, Add tool / Cancel
  .tools
    .sec-head  Tools + count, filter input, sort button
    ul.cards   li > button.card > .thumb(ToolThumb) + .body(title, meta)
```

* The whole uploader is **not** a click target (an earlier draft made the `<section>` clickable;
  svelte-check flagged the keyboard/role warnings and the click-on-section also swallowed
  the `Add a tool by hand` button). The `Upload photo` button and the hidden file input are the
  controls; the drag/drop handlers sit on the section (`role`-free; `aria-label` on the
  section is the only ARIA, so no redundant-role warning).
* `drop` accepts files whose `type` starts with `image/`.
* Cards are `<button>` elements, so keyboard focus and Enter work without extra ARIA.
* Empty states: no tools → "No tools yet…"; filter misses → `Nothing matches “q”`.

## The tokens (`app.css`)

Palette follows the reference app's dark theme: `--bg #0c0e12`, `--panel #161a22`,
`--elevated #1c2230`, `--inset #0f1218`, `--line #1e2530`, `--line-2 #2a3344`,
`--text #e8eaed`, `--muted #8b95a5`, `--dim #5a6577`, `--accent #3b9ece`,
`--accent-hover #2d8bbd`, `--accent-muted #0d2a3a`, `--danger #ff8a80`, `--glass`,
`--glass-b`, `--glass-hover`, `--radius 10px`, `--radius-sm 7px`. The old names (`--bg`,
`--panel`, `--line`, `--text`, `--muted`, `--accent`, `--danger`) are kept so TraceStep,
BinStep, StepBar, BinViewer and ToolDetail keep rendering unchanged until their own changes.
Font stack: Inter → system → sans. Base 13 px (the reference app's density).

## Flow changes

`lib/flow.ts`: `Step = 'home' | 'trace' | 'bin'`, `STEPS[0] = 'Home'`. `prevStep('bin')` now
returns `'trace'` when a photo exists, else `'home'`. `canJump`/`stepStates`/`stepHint`
updated for the rename; `flow.test.ts` rewritten to match (7 cases). `App.svelte` shows
`HomeStep` full width when `step === 'home' && uploaded === null`; otherwise the old
header/StepBar/sidebar/main layout runs, with the sidebar reduced to a name list plus a
`Home` button (fresh upload) so the old steps keep working until they are redesigned.

## Tests first (each fails before the rule exists)

- `lib/home.test.ts` (10): stage order and index; `uploadPath` automatic / not detected /
  paper without corners; `traceSummary` largest-not-first and empty; `sizeLabel`;
  `toolCardMeta` with and without thickness; `whenLabel` four bands; `filterTools`
  case-insensitive, trimmed, empty query.
- `lib/flow.test.ts` (7, rewritten): Home is step 1, hidden-bar start, advance, stored tool
  opens bin, prev from bin → home.
- Gate: `nix build .#checks.x86_64-linux.ui-build` asserts the Home strings in the bundle;
  `ui-tests` PASS line lists the new files.
