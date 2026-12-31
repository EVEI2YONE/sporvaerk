# Tasks — r105-label-surface

- [x] 1.1 label_at overlap fix; label surface (lip top / floor).
- [x] 1.2 Live check, gate, commit, archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| geom | `cargo test -p sporvaerk-geom text` | 3 passed |
| live lipped | curl layout | raised +2.669 (rim), floor engraved −36.43 |
| live plain | curl layout | raised +2.542, engraved −2.415 |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
