# Ticket: A fixture command of the private values self-test other than its commit fails unnoticed

<!-- Filed on 2026-12-30 from the backlog entry
     a-fixture-command-of-the-private-values-self-test-other-than-its-commit-fails-unnoticed, by
     the maintainer's triage of that day (a quick win), without a spec. The review of ticket 01 of
     triage-2026-12-29 found it. The line numbers stand here as on e12adca9. -->

## What to build

Ticket 01 of triage-2026-12-29 (#162) taught `scripts/test-report-private-values.sh` to stop with
exit 2 and name the fixture where a fixture commit fails: `commit_in` (`:62-72`) checks
`git commit`. The other git commands that build a fixture are not checked, and a failure of one
goes unnoticed or is blamed on the wrong step:

- **`repo`** (`:76-85`) runs `git init` (`:79`), `git add base.txt` (`:81`), and
  `git switch -q -c work` (`:83`) unchecked. Its caller reads it as `d="$(repo …)" || exit 2`
  (`:177`), and its last command, `echo "$dir"` (`:84`), gives the status. So a failed `switch`
  leaves the fixture on `main` with exit 0, and a failed `init` is seen only by the commit after
  it, which names its commit as the fault.
- **The steps of the table** (`:181-212`) run `git add` (`stage`, `commit`, `touch`, `merge`),
  `git config` (`config`), and `git switch` (`merge`, `conflict`) unchecked. The step `merge`
  discards the output and the status of `git merge -q --no-ff --no-commit side` (`:202`), so a
  merge that does not start leaves the next commit an ordinary one.
- **The step `conflict`** runs `git merge -q side` (`:208`), which fails by design, since the
  merge stops on the conflict. A check of it must tell that stop from another failure, for
  example by the unmerged path `base.txt` that the stop leaves, or by `MERGE_HEAD`.
- **The copy of the search** for an assignment is made by `git -C "$copy" init -q -b main`
  (`:341`), unchecked too.

A fixture built wrong may let a case pass that reads another tree than its table row names.

The session checks each of these commands. A fixture command that fails stops the self-test with
exit 2 and a message that names the fixture, or the case of the table that builds it, and the
command that failed, in the way `commit_in` names a failed commit (`:68-71`). The stop of the step
`conflict` on its conflict is no failure; any other outcome of that merge is one. New own cases of
the self-test, by `check`, each make one fixture command fail and hold the exit code and the
message, as the cases of the failed commit do (`:263-270`).

The sensor `scripts/report-private-values.sh`, the rows of the table
`scripts/fixtures/report-private-values.txt`, and `.agents/lib/selftest.sh` do not change. The pin
of the git config and the caller's `HOME` that signs (`:42-57`) stay. `SCOUT_PRIVATE_VALUES` stays
unset in every new case: no new case sets it, and the session does not set it. Every value is made
up.

## Acceptance criteria

- [ ] Given `repo` with a command other than its commit made to fail, at least its `switch`, when
  the self-test builds the fixture, then it exits 2, and its message names the fixture and the
  command that failed, and holds no `fixture table:`.
- [ ] Given a step of the table whose `git add`, `git config`, `git switch`, or `git merge` fails,
  when the self-test runs the step, then it exits 2 with a message that names the case and the
  command, for at least one step each of `stage`, `config`, and `merge`.
- [ ] Given the step `conflict`, when its merge stops on the conflict, then the self-test goes on;
  and given that merge made to fail otherwise, for example on a fixture without the branch
  `side`, then it exits 2 with a message that names the case and the merge.
- [ ] Given the `git init` of the copy of the search made to fail, when the self-test reaches it,
  then it exits 2 with a message that names the copy.
- [ ] Given the new own cases, when they run against the self-test as it stands on the base, then
  each fails: the run is seen to fail before the fix.
- [ ] Given the self-test with the fix, when it runs, then every case passes, with no row of the
  table changed.
- [ ] Given the change, when
  `git diff <base> -- scripts/test-report-private-values.sh | grep -n '^+.*SCOUT_PRIVATE_VALUES'`
  runs, then each line it prints is a line of the step loop as on the base (`:180`, `:184-187`),
  moved or indented anew and otherwise the same: no new line names the variable.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/test-report-private-values.sh` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/test-report-private-values.sh`: `commit_in` (`:59-72`), `repo` (`:74-85`),
  the loop over the steps (`:181-212`) in the loop over the table (`:170-235`), the own cases
  of the failed commit and subject (`:263-280`), and the copy of the search (`:339-343`).
- Read only: `.agents/lib/selftest.sh`, `check` and `table_holds`;
  `scripts/fixtures/report-private-values.txt`, its steps.
- The ADRs that bind the path, by `nuc sense binding-adrs --compact --path
  scripts/test-report-private-values.sh`. A fix of a self-test changes no clause of them.
- The golden path: ticket 01 of triage-2026-12-29 (#162), `commit_in` and its own cases.
- The seam: the self-test's own cases by `check`, each run in a subshell.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new own cases decide criteria 1 to 4, and their run against the base criterion 5. The
  self-test decides criterion 6, `git diff` criteria 7 and 8, and the gate criterion 9.
- The scope is one self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The script is a
  sensor's self-test. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a fixture command that fails without exit 2, a stop of the step
  `conflict` taken for a failure, a changed row, a real value in a file, or a line outside the
  self-test. The revert undoes it. The new cases, red on the base and green after, and the green
  table prove it right.
- Stop: the session writes what it found here and hands off where the fix would change the sensor,
  a row of the table, or `.agents/lib/selftest.sh`, which a take-up of the template owns; where a
  case needs a real value, or `SCOUT_PRIVATE_VALUES` set in the session; or where the checks stay
  red after three attempts.
