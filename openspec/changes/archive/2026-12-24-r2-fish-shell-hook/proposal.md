# Proposal — r2-fish-shell-hook

## Why

Opening the repository in fish printed `fish: Unexpected '}' found, expecting ')'` on the
`} >&2` line of the devshell banner.

The banner was a bash braced group written inline in `shellHook`. `nix develop` runs the hook
under its own bash, but nix-direnv writes `.direnv/flake-profile-<hash>.rc` which does
`eval "${shellHook:-}"` **in the shell that entered the directory** — fish here. The shell
still loaded (cargo on PATH, `CARGO_TARGET_DIR=target`), but every `cd` into the repository
printed the parse error first, which reads as a broken environment.

## What Changes

- `nix/devshell.nix`: the banner moves into a `writeShellApplication` (`sporvaerk-banner`) and
  `shellHook` becomes one command word, `${banner}/bin/sporvaerk-banner || true` — the same
  single token in bash, zsh, fish and POSIX sh, and the script itself writes to stderr only.
- `nix/checks.nix`: new `checks.devshell-hook` — asserts the hook text is ONE line that is a
  single store path optionally followed by `|| true`, passes `bash -n` and
  `fish --no-execute`, and that sourcing it under bash and under fish leaves stdout empty and
  puts the banner on stderr.

## Impact

Devshell only. `checks.devshell-hook` is the regression proof; a bash-only construct in
`shellHook` now fails the gate instead of a user's login shell.
