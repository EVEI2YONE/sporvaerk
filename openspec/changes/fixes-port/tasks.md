# Tasks — fixes-port

- [x] 1.1 One commit per fix, each with its test where `fixes` had one.
- [ ] 1.2 Gate: `cargo test --locked`, `pnpm test`, `pnpm check`, `nix flake check`, then archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| core rules | core sources built alone with `rustc --test`, serde derives stripped | 50 passed |
| everything else | not run | not built |
