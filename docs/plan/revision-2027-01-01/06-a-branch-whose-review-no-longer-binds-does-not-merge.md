# Ticket: A branch whose review no longer binds does not merge

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A check to write, and the decision that makes a
     sensor a check (NUC-checks-run-by-nuc §4): of the twelve merges #190 to #201, two merged on a
     base their review had not seen, and two carried commits after the review beyond what
     NUC-main-only-via-pr §8 exempts. -->

## What to build

[NUC-main-only-via-pr §8](../../adr/NUC-main-only-via-pr.md) lets a review bind while the head
keeps the tree and the base it saw. A change of the base needs a review of the whole branch.
`nuc sense review-binding` reports whether a hand-off still binds the head, and fails nothing.

In the merges of G-11 the review did not bind the head that merged four times out of twelve:

- #192 and #198 were each rebased onto a `main` that had gained another merge meanwhile (#191,
  #197), by `nuc branch ready`, and merged without a review of the new base. The range-diff of
  #198 shows its patch unchanged; #192 gained the file of #191.
- #191 and #193 each carried a commit after the last review that the hand-off named as taken in
  the reviewer's wording. #191's also added citations and a rewrap beyond that wording, and
  #193's renamed a test and added a line of its fixture.

No check read any of it, and the dispatcher merged on green checks. Two ways were open:

- a project check that `nuc gate` runs in CI on the pull request, declared in `nuc.toml`, that
  fails where `nuc sense review-binding` reports that the hand-off does not bind the head; or
- a step of the dispatcher that runs the sensor before each merge and stops on its report.

The first makes the sensor a check, which a decision must make
([NUC-checks-run-by-nuc §4](../../adr/NUC-checks-run-by-nuc.md)): it goes through `propose-adr`
first. The second is a clause of the harness, so it goes through `propose-adr` too, and no check
holds it.

The maintainer chose the first on 2027-01-01 (point 34 of the decisions): a check, through a
proposed ADR the maintainer accepts, that fails a pull request whose head no longer matches its
`Reviewed-tree` or `Reviewed-base`. The ticket builds that check, and no step of the dispatcher.

## Acceptance criteria

- [ ] Given the maintainer's choice of point 34, when the session starts, then it proposes the
  ADR that makes the sensor a check, and the maintainer accepts it before the check is built.
- [ ] Given a branch whose hand-off names a base other than its merge base with `main`, when the
  check runs, then it fails and names the reviewed and the actual base.
- [ ] Given a branch whose head keeps the reviewed tree and base, when the check runs, then it
  passes.
- [ ] Given a branch with a commit after the reviewed tree, when the check runs, then it
  names that commit, so that the case of the hand-off is checked against
  [NUC-main-only-via-pr §8](../../adr/NUC-main-only-via-pr.md).
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `docs/adr/` (the proposed ADR), `nuc.toml`, `scripts/` (a check of the project's own
  and its self-test).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  NUC-main-only-via-pr §2 and §8, NUC-checks-run-by-nuc §2 and §4, and
  DEV-agent-harness-of-three, the harness ADR.
- `CONTRIBUTING.md`, *Integration branches*, step 7, on what `nuc branch ready` rebases.
- `nuc explain review-binding`.
- `docs/adr/DEV-agents-merge-bound-green-branches.md`, rejected on 2026-12-30, whose clause 2
  made the report of `nuc sense review-binding` a condition of the merge: context for the
  maintainer's choice and for the new ADR.

## Blocked by

- None (can start immediately)

## Mode

with the human: it proposes the ADR that makes a sensor a check, the maintainer accepts it, and
it touches what the harness ADR keeps with the maintainer, the merge of a branch.
