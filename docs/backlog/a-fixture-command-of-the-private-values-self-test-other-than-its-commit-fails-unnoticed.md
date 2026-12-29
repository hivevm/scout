# A fixture command of the private values self-test other than its commit fails unnoticed

**Observed:** Ticket 01 of triage-2026-12-29 (#162) taught the self-test of the private values
sensor to stop with exit 2 and name the fixture where a fixture commit fails: `commit_in` checks
`git commit`. The other git commands that build a fixture are not checked, and a failure of one
goes unnoticed or is blamed on the wrong step:

- `repo` runs `git init`, `git add base.txt`, and `git switch -q -c work` unchecked. It is called
  as `d="$(repo …)" || exit 2`, and its last command, `echo "$dir"`, gives the status, so a
  failed `switch` leaves the fixture on `main` with exit 0. A failed `init` is seen only by the
  commit after it, which then names its commit as the fault.
- The steps of the table run `git add` (`stage`, `commit`, `touch`, `merge`), `git config`
  (`config`), and `git switch` (`merge`, `conflict`) unchecked. The `git merge -q --no-ff
  --no-commit side` of the step `merge` has its output and status discarded, so a merge that
  does not start leaves the next commit an ordinary one.
- The `git merge -q side` of the step `conflict` fails by design, since the merge stops on the
  conflict. A check of it must tell that stop from another failure.
- The copy that the search for an assignment reads is made by a `git init` (line 341) that is
  unchecked too.

A fixture built wrong may let a case pass that reads another tree than its table row names.

**Where:** `repo`, the step loop, and the copy of the search (line 341) in
`scripts/test-report-private-values.sh`. Found by the review
of ticket 01 of triage-2026-12-29, decided by the maintainer's dispatcher by the review's
recommendation.
