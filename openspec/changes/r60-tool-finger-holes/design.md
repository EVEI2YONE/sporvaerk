# Design — r60-tool-finger-holes

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `POST /api/tools/{id}/finger-holes` replaces the whole list, like `POST /api/tools/{id}/outline` replaces the ring | per-hole PATCH/PUT (more surface, a torn half-state) | api test `setting_finger_holes_changes_the_bin_volume`: same tool, 0 → 1 radius-3 cylinder, the bin loses exactly the inscribed prism at 20 mm (the existing `a_stored_finger_hole_is_cut_into_the_bin` oracle) |
| 2 | Validation: every cut's numbers finite, `radius > 0`, positive width/height when present; else 409 naming the field | accept whatever serde parses (a NaN or negative radius reaches the kernel) | api test `finger_holes_are_validated`: radius 0 → 409, NaN → 409, an empty list clears → 200 with `finger_holes: []` |
| 3 | The UI's add posts a **stadium notch straddling the long edge** (44 × 26 mm, rotation 0 wide/square, 90 tall), the legacy pinch-notch rule (m27), not a hole at the centre | a circle at the origin (inside the pocket: cuts nothing — `a finger hole beside the pocket …` test) | vitest `notchAtLongEdge`: wide outline → (0, minY) rot 0 w44 h26; tall outline → (minX, 0) rot 90; square → rot 0 |
| 4 | A holes change calls `onupdated(tool)` and re-requests the board, so every pocket of that tool rebuilds | local state only (the bin would still be the old one) | browser proof: adding a notch changes the `x-sporvaerk-volume-mm3` header |
| 5 | The geometry requirement (where the finger-hole behaviour is stated) carries the route delta; the ui drawer requirement carries the editor | a duplicate requirement in `tools` | `validate --all --strict` clean; the geometry-spec requirement is edited in place, not duplicated |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `cargo test -p sporvaerk-api setting_finger_holes` / `pnpm test -- holes` | see tasks |
