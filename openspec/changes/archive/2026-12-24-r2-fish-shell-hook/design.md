# Design — r2-fish-shell-hook

## Decision

Keep the banner, but as a script invoked by one command word instead of inline shell text.

| Option | Verdict |
| --- | --- |
| A fish+bash compatible inline hook (`echo … >&2` per line, no braces) | rejected: still has to avoid every bashism twice over and grows with the banner; nothing stops the next literal from breaking it |
| Drop the banner | rejected: it is the discoverability of the commands, and the hook is where a devshell says what it is for |
| **A `writeShellApplication` per banner, hook is one word** | **taken**: the hook text is the same single token in every shell, the script is shellcheck-ed at build time, and `|| true` keeps a missing tool from blocking the shell |

## What the probe got wrong first, and what the check now asserts

A parse test on one fish version is **not** proof. Measured:

- fish 4.9.3 (this host) **accepts** the old hook: `{ echo "$(rustc --version | cut …)" } >&2`
  is valid there.
- fish 3.7.1 (nixos-24.11) **rejects** it: `command substitutions not allowed here`.

So the user's error comes from a fish whose parser refuses a command substitution inside a
braced group, and `fish --no-execute` on the installed 4.9.3 would have passed the buggy hook —
a vacuous check. `checks.devshell-hook` therefore asserts the property that cannot hit that
class on any fish: the hook is **one line, one store path, optionally followed by `|| true`**,
and nothing else. The old hook fails that on any fish; the red proof is below.

## Why `/build/home` for fish

fish refuses to start without a writable `$HOME` (`can not save history … '/homeless-shelter/.local/share/fish'`
— Permission denied). `/build-home` is not creatable inside the sandbox; `/build/home` is.
