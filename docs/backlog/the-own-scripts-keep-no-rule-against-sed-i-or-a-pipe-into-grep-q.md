# The own scripts keep no rule against `sed -i` or a pipe into `grep -q`

**Observed:** Before template release v0.15.0, the template's shell lint held every tracked shell
script of this project to two text rules beside ShellCheck:

- no GNU `sed -i`, which BSD sed reads as taking a suffix;
- no pipe into `grep -q` under pipefail, which fails as no match when the producer dies of
  SIGPIPE, and only under load.

The take-up of v0.16.0 removed the lint with the template's scripts, and nuc 0.15.0 carries
neither rule. The rules left with no word of the template's notes: those of v0.15.0 ask a project
to declare ShellCheck over its own scripts, "the shell lint covered them before", and the notes
of v0.15.0 to v0.17.0 name neither rule. Ticket 02 of the spec nuc-v0-16-0 left them out by its
decision C, and nothing in the tree holds the project's own scripts to them now.

No own script breaks either rule today:
`git grep -n -E 'sed -i|\| *grep -q' -- scripts .github/scripts` prints nothing on 2026-12-27.
The `grep -q` rule guards against a flaky check, which a passing run does not show.

**Where:** the project's own scripts under `scripts/` and `.github/scripts/`. The template's half
is hivevm/nuc-tools#218 (open since 2026-12-25), which asks nuc to port the two rules or to
record that they are dropped. A check of the project's own comes only if #218 is declined. Found
by the design revision of 2026-12-27, review round 1, lesser 4. The maintainer's third triage of
2026-12-27 dropped draft 22 of that revision, which asked the same.
