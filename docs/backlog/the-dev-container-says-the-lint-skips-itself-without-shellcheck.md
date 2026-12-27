# The Dev Container says the lint skips itself without ShellCheck

**Observed:** The comment on `postCreateCommand` in `.devcontainer/devcontainer.json:40-42` says
that the pre-push hook "runs the shell lint CI runs; without it the lint skips itself locally".
The skip was that of `scripts/check-shell.sh`, which `c6d31bd` deleted with the take-up of
v0.16.0. Under nuc 0.15.0 the checks "ShellCheck" and "Own ShellCheck" of `nuc.toml` run
`shellcheck` itself. `nuc gate --only ShellCheck` on a PATH without it fails with exit code 1:
"no absolute entry of the PATH holds the program 'shellcheck' of the check 'ShellCheck'". So the
lint does not skip itself: a gate that runs it without ShellCheck fails. And "the shell lint"
names a script that no longer exists.

**Where:** `.devcontainer/devcontainer.json:40-42`, the comment on `postCreateCommand`.
