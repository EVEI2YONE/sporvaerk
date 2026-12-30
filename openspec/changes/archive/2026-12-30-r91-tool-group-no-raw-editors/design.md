# Design — r91-tool-group-no-raw-editors

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Remove the "Edit the outline points" section outright | keeping it behind a debug flag (still exposed) | browser: `outline-input`, `save-outline`, `sec-outline` all absent |
| 2 | Remove the stations textarea, depth step and Save profile button; keep the profile as one read-only line | explaining the stations format with a tip (the user still has to type a table) | browser: `stations-input`, `step-input`, `save-profile` absent; `profile-note` reads `2 stations · 13–33 mm · step 0.1 mm` |
| 3 | The line is a pure `profileSummary(stations, stepMm)` in drawer.ts | formatting in the component | vitest: empty -> `no thickness profile — the pocket takes the cutout depth`; 2 stations -> `2 stations · 13–33 mm · step 0.1 mm`; 1 station, no step -> `1 station · 20 mm` |
| 4 | Drop the `depths` line and the `stationsText`/`outlineText` state, `saveOutline`, `saveProfile`, `parseStations`/`formatDepths` imports | leaving dead state and functions | `pnpm check` 0 warnings after removing the now-unused CSS (`.sub`, `.drawer-body textarea`, `.depths`) |
| 5 | The API endpoints stay | removing them (the trace/profile pipeline still uses the store) | `cargo test` unchanged, 105 api tests pass |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | Tool group carried a stations textarea, a depth step, Save profile, a pocket-depths line and an "Edit the outline points" details with a JSON textarea |
| After | see tasks.md | |
