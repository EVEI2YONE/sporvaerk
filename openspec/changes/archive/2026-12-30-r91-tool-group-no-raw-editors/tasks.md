# Tasks — r91-tool-group-no-raw-editors

- [x] 1.1 BinStep: remove the raw editors; drawer.ts: `profileSummary`.
- [x] 1.2 Spec delta + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui tests | `pnpm test` | 312 passed (3 new for `profileSummary`: empty -> `no thickness profile — the pocket takes the cutout depth`; 2 stations -> `2 stations · 13–33 mm · step 0.1 mm`; 1 station -> `1 station · 20 mm`) |
| ui check | `pnpm check` | first run 5 unused-CSS warnings (`.drawer-body textarea`, `.sub`, `.sub summary`, `.sub textarea`, `.sub button`); removed -> 0 errors, 0 warnings |
| build | `pnpm build` | built |
| Tool group, live | browser, Wera | `stations-input` false, `step-input` false, `save-profile` false, `outline-input` false, `save-outline` false, `sec-outline` false; 0 textareas in the drawer |
| Read-only line, live | browser | `profile-note` = `2 stations · 13–33 mm · step 0.1 mm`; Tool summary `2 stations` |
| Still there | browser | `turn`, `straighten`, `add-notch` present |
| Validate | `nix run .#openspec -- validate r91-tool-group-no-raw-editors --strict` | valid (prose 470 chars) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r91-tool-group-no-raw-editors --yes` | archived as `2026-12-30-r91-tool-group-no-raw-editors`; ui ~1 modified |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- `POST /api/tools/{id}/thickness-profile` and `POST /api/tools/{id}/outline` remain on the API.
- A thickness profile can no longer be set from the UI; if a readable editor is wanted later
  (a graph, or thickness at each end), it is a separate change.
