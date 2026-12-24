# Tasks — r2-fish-shell-hook

- [x] 1.1 Move the banner into `sporvaerk-banner` (`writeShellApplication`) and reduce
  `shellHook` to one command word.
- [x] 1.2 `checks.devshell-hook`: one-line/single-path rule, `bash -n`,
  `fish --no-execute`, source under both, stdout empty and banner on stderr in both.
- [x] 1.3 Prove the check fails on the old hook.
- [x] 1.4 Prove the real path: `direnv export fish` into a fish `source` in a fresh cache.
- [x] 1.5 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The new hook passes the check | `nix build .#checks.x86_64-linux.devshell-hook` | `PASS shellHook is one shell-agnostic command, parses and runs in bash and fish; banner on stderr only; stdout empty in both` |
| The check fails on the old hook | `nix/devshell.nix` restored to `a71180b`, `nix build .#checks.x86_64-linux.devshell-hook` | build failed (`shellHook must be one store path, optionally followed by '|| true'`) |
| Fish 4.9.3 alone would not have caught it | `fish --no-execute` on the old hook text | exit 0 (accepted) — hence the one-line rule instead of a parse test |
| fish 3.7.1 rejects the old hook | `nixos-24.11#fish --no-config --no-execute old_hook` | `line 3: command substitutions not allowed here` (exit 127) |
| The real path the user hit | fresh `.direnv`, `direnv export fish` in a clean `HOME`, then `fish --no-config -c 'source env.fish; which cargo; echo $CARGO_TARGET_DIR'` | export exit 0; stderr carries the banner and no syntax error; `/nix/store/…-cargo-1.99.0/bin/cargo`; `target=target` |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` |
