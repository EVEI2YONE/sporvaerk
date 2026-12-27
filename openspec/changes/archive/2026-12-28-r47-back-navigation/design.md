# Design — r47-back-navigation

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A recorded view trail (`trail: View[]`) pushed by one `navigate(to)`; `← Back` pops it | a fixed parent chain (bin → trace → home) — it loses where you actually came from: a bin opened from the library has no trace stop; browser history (`pushState`) — deferred | browser: bin → `← Back` → trace (`← Back to home` now), trace → `← Back` → home, home → `resume-trace` → trace still 49 points |
| 2 | Home is the root: `pushTrail(…, to === 'home')` clears the trail | keeping the trail through home (a Back from home would leave the app's root) | `nav.test.ts`: `pushTrail(['home','trace'], 'bin', 'home')` → `[]`; `backFrom([])` → null |
| 3 | With an empty trail, Back evaluates to home (`backTargetFor`) so every view but home always has a way back | hiding Back on an empty trail (a library-opened bin would have no way out) | browser: library-opened bin shows `← Back to home`, pressing it lands on home |
| 4 | Home renders no header and no nav controls; the brand + stops live in the App header on trace and bin only | a header on home (duplicates `HomeStep`'s own bar) | browser: at home `nav-back` and `nav-stops` absent |
| 5 | Navigation never clears the photo: `goHome` keeps `uploaded`; `HomeStep` shows `← Return to the trace in play` while one is in play | keeping the old destructive `goHome` (`uploaded = null`) — a Back to home would strand the trace | browser: trace → brand → home shows `resume-trace`; clicking it returns to 49 points and the dock |
| 6 | One idiom: the header. The aside's `Home` / `← Back to trace` buttons are removed | two navigation idioms in one app (aside on bin, header elsewhere) | grep: no `back-home` / `back-trace` in `ui/src`; browser `asideOld: false` |
| 7 | Stops are buttons only when reachable, a `span` with `aria-current="page"` for the current view; trace only offered while a photo is in play | always three buttons (Trace would lead to an empty workbench with no photo) | browser at bin with photo: 3 stops, bin current; `viewStops('bin', false, true)` → `['home','bin']` |
| 8 | No Escape / Alt+← binding | reusing Escape (the point editor's key: help → selection → Edit) | spec carries no keyboard nav; editor keys unchanged (vitest 182 passed) |
| 9 | Back labels name the destination (`← Back to home` / `← Back to the trace` / `← Back to the bin`) | a bare `← Back` (the user has to guess where it lands) | `nav.test.ts` `backLabel`; browser reads `← Back to the trace` on the bin view |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- nav` before `nav.ts` | `Cannot find module './nav' imported from …nav.test.ts`; 167 old tests passed |
| UI suite | `pnpm test`; `pnpm check` | 15 files, **182 passed**; svelte-check 0 errors 0 warnings |
| Home has no nav | browser | `nav-back: false, stops: false, resume: false` |
| Trace after upload | browser | `← Back to home`; stops `Home`, `Trace*` (Trace `aria-current=page`) |
| Bin after Generate bin | browser | `← Back to the trace`; stops `Home`, `Trace`, `Bin*`; aside old buttons `false` |
| Back bin → trace | browser | `← Back to home`, stops `Home`, `Trace*`, `Bin`; **49 points**, dock present |
| Back trace → home | browser | home true, `resume-trace` `← Return to the trace in play`, no nav |
| Resume | browser | `← Back to home`, **49 points**, dock present |
| Brand from trace | browser | home true, `resume-trace` present (photo kept; no longer destructive) |
| Library-opened bin | browser | `← Back to home`, stops `home`, `trace`, `bin*`; Back → home |
| Stops jump | browser | from trace, `nav-stop-bin` is a BUTTON → bin (`Bin*`); from bin, `nav-stop-home` → home |
