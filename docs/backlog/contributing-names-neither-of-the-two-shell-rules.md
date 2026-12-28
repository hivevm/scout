# CONTRIBUTING names neither of the two shell rules

**Observed:** Ticket 10 of triage-2026-12-28 took up nuc 0.16 and turned on `shell/sed-in-place`
and `shell/grep-q-pipefail` in `nuc.toml`. `CONTRIBUTING.md` is incomplete since, not false. Its
paragraph on the own scripts says the declared ShellCheck lints each script and the review holds
the rest, with `shell/mode` and `boundary/core` for those under `scripts/`. Its paragraph on
`nuc.toml` names only the `hook/` rules and the list nuc carries as what the `rules` turn on.
Neither names the two shell rules. The ticket's paths left the file out, and both rounds of its
review recommended an entry here.

**Where:** the paragraph on the own scripts and the paragraph on the `rules` of `nuc.toml` in
`CONTRIBUTING.md`, and the line of `nuc.toml` in the layout of the repository. A fix names the two
rules beside `shell/mode` and among the rules `nuc.toml` turns on.
