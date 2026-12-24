# backend spec delta — r2

## MODIFIED Requirements

### Requirement: The dev shell is cached by nix-direnv

The flake MUST expose a default dev shell carrying rustc, cargo, clippy, rustfmt,
cargo-nextest and openspec from its own pin, with `.envrc` containing `use flake`, and the
shell hook MUST write its banner to stderr only. Because nix-direnv evals the hook in the
shell that entered the directory, the hook MUST be shell-agnostic: one line, one store path,
optionally followed by `|| true`, with no command substitution, braced group, list, pipe or
redirection.

#### Scenario: Entering the directory reuses the cached shell

- **WHEN** `direnv exec . rustc --version` runs after the shell has been cached
- **THEN** a `.direnv/flake-profile-*` exists and the call returns without re-evaluating

#### Scenario: The hook does not corrupt stdout

- **WHEN** `nix develop -c jq -n '{ok:true}' 2>/dev/null` runs
- **THEN** stdout is valid JSON

#### Scenario: Fish sources the hook without a syntax error

- **WHEN** `direnv export fish` is sourced by fish
- **THEN** fish prints the banner to stderr, reports no syntax error, and the exported
  environment still provides `cargo` and `CARGO_TARGET_DIR`

#### Scenario: A bash-only hook fails the gate

- **WHEN** `shellHook` is a braced group or command substitution instead of one command word
- **THEN** `checks.devshell-hook` fails and names the offending hook text
