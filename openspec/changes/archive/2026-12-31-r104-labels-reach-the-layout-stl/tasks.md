# Tasks — r104-labels-reach-the-layout-stl

- [x] 1.1 Layout route + UI options carry labels; nest route cleaned; licence added.
- [x] 1.2 Test, spec, gate, commit, archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| api label test | `cargo test -p sporvaerk-api a_layout_label` | 1 passed (raised > plain, engraved < plain) |
| licence | curl upstream DejaVu LICENSE | 8816 bytes, Bitstream Vera + DejaVu public domain |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
