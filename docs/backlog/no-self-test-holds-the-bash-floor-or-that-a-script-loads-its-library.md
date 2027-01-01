# No self-test holds the bash floor or that a script loads its library

**Observed:** `scripts/lib/bash.sh` says of its unset of git's local variables "The self-tests
of the skills hold it". The project has no such self-test: none sets `BASH_GUARD_VERSION`, and
none starts a script with `GIT_DIR` set. The project's scripts run under `set -uo pipefail`
without `-e`. A `source` line that names no file prints an error, and the script goes on
without the floor, or without `enter_root` and `rest_args`. `scripts/check-secrets.sh` with a
wrong path to `root.sh` still prints "Secret scan passed". ShellCheck follows the directive and
not the `source` line, so it passes while the directive is right. The move of the library to
`scripts/lib/` (issue #207) showed by hand, once, that each of the eight scripts loads both
files: `--no-such-option` exits 2 with `unknown argument`, and `BASH_GUARD_VERSION=3.2` exits 2
with `needs bash 4.4`.

**Where:** `scripts/lib/bash.sh`, and the `source` lines of the 16 scripts under `scripts/` and
`.github/scripts/`.

Drafted: 2027-01-01
