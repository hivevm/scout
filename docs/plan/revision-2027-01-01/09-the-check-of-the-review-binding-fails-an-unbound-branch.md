# Ticket: The check of the review binding fails an unbound branch

<!-- Cut on 2027-01-01 from ticket 06 of this revision, whose ADR and check together were
     estimated above the 400 lines of NUC-large-work-is-planned §3. Its origin is ticket 06's:
     four of the twelve merges #190 to #201 merged on a head their review did not bind. -->

## What to build

Ticket 06 of this revision proposes the ADR that makes `nuc sense review-binding` a check,
and the maintainer agrees to it (point 34 of the decisions of 2027-01-01). After this ticket
the check stands: a check of the project's own that `nuc.toml` declares, run where the ADR says,
fails a branch whose hand-off no longer binds its head, and names why. It runs the sensor and
reads its report. It decides nothing the ADR leaves open.

The estimate is about 270 changed lines:

- the check under `scripts/`, about 75: `.github/scripts/check-action-refs.sh` has 48 lines,
  and the cases of a missing hand-off come on top;
- its self-test, about 180, which builds a repository per case with a hand-off commit and its
  trailers, as `.github/scripts/test-check-pins.sh` (213) builds its cases;
- the two tables of the check and its self-test in `nuc.toml`, and the two scripts in the list
  of the ShellCheck table, about 15.

## Acceptance criteria

- [ ] Given a branch whose hand-off names a base other than its merge base with `main`, when the
  check runs, then it fails and names the reviewed and the actual base, and a case of the
  self-test decides it.
- [ ] Given a branch whose head keeps the reviewed tree and base, when the check runs, then it
  passes, and a case of the self-test decides it.
- [ ] Given a branch with a commit after the reviewed tree, when the check runs, then it names
  that commit, and it fails or passes as the ADR of ticket 06 decides for that commit under
  [NUC-main-only-via-pr §8](../../adr/NUC-main-only-via-pr.md), and a case of the self-test
  decides it.
- [ ] Given a branch without a hand-off commit, when the check runs where the ADR says it runs,
  then it does what the ADR decides for that case, and a case of the self-test decides it.
- [ ] Given the check with its comparison of the base taken out, when the self-test runs, then it
  fails; the hand-off names the case that failed.
- [ ] Given the check and its self-test, which cites the ADR of ticket 06 by `Verifies:`,
  when the maintainer flips that ADR to accepted, then the flip changes its header line
  and its line of `docs/adr/README.md` alone, in a commit of `docs/adr/` only, and
  `nuc check` passes.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `nuc.toml`, `scripts/` (the check and its self-test),
  `docs/adr/` (the status of the ADR of ticket 06 and its line of the index).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  the ADR of ticket 06, NUC-main-only-via-pr §8, and NUC-checks-run-by-nuc §2 and §4.
- `nuc explain review-binding`.
- The golden path: `.github/scripts/check-action-refs.sh` and its self-test, and the helpers of
  `scripts/lib/selftest.sh`.

## Blocked by

- docs/plan/revision-2027-01-01/06-a-branch-whose-review-no-longer-binds-does-not-merge.md

## Mode

with the human, the Mode of ticket 06 it was cut from: the check decides the merge of every
pull request, those the dispatcher merges unattended among them, and a check that passes where
it must fail lets an unbound branch merge unnoticed. The conditions of
[NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md) ask how a wrong result
is noticed, and no test outside this ticket's own self-test would notice it.
