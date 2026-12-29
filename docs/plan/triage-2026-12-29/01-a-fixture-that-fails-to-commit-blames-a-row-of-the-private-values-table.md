# Ticket: A fixture that fails to commit blames a row of the private values table

<!-- Filed on 2026-12-29 from the backlog entry
     a-fixture-that-fails-to-commit-blames-a-row-of-the-private-values-table, by the maintainer's
     triage of that day (a quick win), without a spec. The review of ticket 02 of
     triage-2026-12-28 found it. The line numbers stand here as on ea144e91. -->

## What to build

`scripts/test-report-private-values.sh` builds a git repository per case of its table and commits
the steps of the case by `commit_in` (`:58-65`) inside the loop over the steps (`:167-198`). It
does not look at whether a commit was made. `expectation` (`:139-154`) then reads a subject
`HEAD` or `HEAD~<n>` of a field by `git rev-parse --short` (`:150`) and takes what it prints,
empty or not, as the subject. When a fixture commit fails, as it did with the pin of the git
config taken out by hand, the self-test stops with exit 2 and
`fixture table: '<field>' is no key and subjects`, from `table_holds` in `.agents/lib/selftest.sh`
(`:82-96`). That message blames a sound row of the table: the commit was never made. Where only a
later commit fails, `HEAD` may resolve to an earlier commit, and the case fails on a hash that the
table did not mean.

The session makes a failed fixture commit, and a subject that resolves to no commit, stop the
self-test with a message that names the fixture and the cause, not the table:

- **The commit.** A fixture commit that fails, of `repo` or of a step, stops the self-test with
  exit 2 and a message that names the case, or the fixture of the self-test's own cases, and that
  its commit failed.
- **The subject.** A subject `HEAD` or `HEAD~<n>` that `git rev-parse` does not resolve stops the
  self-test with exit 2 and a message that names the case and the subject, before `table_holds`
  reads the field.
- **Two cases that fail without it.** Two own cases of the self-test, by `check`, each run in a
  subshell. One makes a fixture commit fail, for example a commit with nothing to commit or one
  under a signing config. The other reads a field whose subject `HEAD~<n>` names no commit of
  its fixture. Each holds the exit code and that the message names the fixture, or the case and
  the subject, and not the table.

The sensor `scripts/report-private-values.sh`, the rows of the table
`scripts/fixtures/report-private-values.txt`, and `table_holds` do not change. The pin of the git
config (`:41-43`) and the caller's `HOME` that signs (`:50-56`) stay. `SCOUT_PRIVATE_VALUES` stays
unset in every case: no new case sets it, and the session does not set it. Every value is made up.

## Acceptance criteria

- [ ] Given a fixture whose commit fails, when the self-test builds it, then the self-test exits
  2, and its message names the fixture and the failed commit, and holds no `fixture table:`.
- [ ] Given a field whose subject `HEAD~<n>` names no commit of the fixture, when the self-test
  reads the field, then it exits 2 with a message that names the case and the subject.
- [ ] Given the two new own cases, when they run against the self-test as it stands on the
  base, then each fails: the run is seen to fail before the fix.
- [ ] Given the self-test with the fix, when it runs with no `.gitconfig` in the caller's `HOME`,
  then every case passes, with no row of the table changed.
- [ ] Given the change, when
  `git diff <base> -- scripts/test-report-private-values.sh | grep -n '^+.*SCOUT_PRIVATE_VALUES'`
  runs, then it prints nothing.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-report-private-values.sh` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-report-private-values.sh`: the pin and the caller's `HOME` (`:41-56`),
  `commit_in` (`:58-65`), `repo` (`:67-78`), `expectation` (`:139-154`), the loop over the steps
  (`:167-198`), and the own cases by `check` (`:221-245`).
- Read only: `.agents/lib/selftest.sh`, `table_holds` (`:67-96`) and `check`;
  `scripts/fixtures/report-private-values.txt`, its header on the subjects `HEAD` and `HEAD~<n>`
  (`:16`).
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  scripts/test-report-private-values.sh`. A fix of a self-test changes no clause of them.
- The golden path: ticket 02 of triage-2026-12-28 (0e6a0618), the pin and its own case under the
  caller's `HOME`.
- The seam: the self-test's own cases by `check`, and its run under the caller's `HOME`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The two new own cases decide criteria 1 and 2, one each, and their run against the base
  criterion 3. The self-test decides criterion 4, `git diff` criteria 5 and 6, and the gate
  criterion 7.
- The scope is one self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The script is a
  sensor's self-test. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a failed commit that still blames the table, a self-test that stays
  green with a failing fixture commit, a changed row, a real value in a file, or a line outside the
  self-test. The revert undoes it. The two new cases, red on the base and green after, and the
  green table prove it right.
- Stop: the session writes what it found here and hands off where the fix would change the sensor,
  a row of the table, or `.agents/lib/selftest.sh`, which a take-up of the template owns; where
  `BASE` would have to change; where a case needs a real value, or `SCOUT_PRIVATE_VALUES` set in
  the session; or where the checks stay red after three attempts.
