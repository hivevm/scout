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
`Reviewed-tree` or `Reviewed-base`. No step of the dispatcher is built.

This ticket proposes that ADR and hands it to the maintainer. It lands as proposed once
the maintainer has agreed to its decision. Ticket 09 of this revision builds the check,
and the maintainer's flip to accepted lands with it: `nuc check` fails on an accepted ADR
that no test cites
([NUC-decisions-cite-tests §3](../../adr/NUC-decisions-cite-tests.md)), and the self-test
that cites this ADR is ticket 09's. The ADR and the check together were estimated at about 420
changed lines, above the 400 of
[NUC-large-work-is-planned §3](../../adr/NUC-large-work-is-planned.md), and the check must not be
built before the maintainer has agreed to the ADR's decision. This ticket's estimate is about
150 lines: the ADR, about 145, between the lengths of `SEC-action-references-by-nuc-sense` (104
lines) and `OPS-mutants-as-declared-sensor` (162), the two that made a sensor a check before;
and its line of the index in `docs/adr/README.md`.

## Acceptance criteria

- [ ] Given the maintainer's choice of point 34, when the session proposes the ADR that makes
  the sensor a check, then the ADR decides, each in a clause of its own:
  - that the check fails where the hand-off names a base other than the branch's merge base
    with `main`, and names the reviewed and the actual base;
  - what the check does where a commit follows the reviewed tree: it names that commit, so
    that the case of the hand-off is checked against
    [NUC-main-only-via-pr §8](../../adr/NUC-main-only-via-pr.md), and the ADR says whether
    it fails on it;
  - where the check runs, in CI on the pull request or in the local `nuc gate` as well, and what
    it does on a branch that has no hand-off commit yet.
- [ ] Given the proposed ADR, when the maintainer has reviewed it, then the hand-off names
  the commit of ADRs the maintainer agreed to, and the ADR stays proposed; or the session
  hands off with the maintainer's objection, and nothing lands.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `docs/adr/` (the proposed ADR and its line of `docs/adr/README.md`).
- The ADRs that bind the path, by `nuc sense binding-adrs --compact --path docs/adr`;
  NUC-main-only-via-pr §2 and §8, NUC-checks-run-by-nuc §2 and §4, and
  DEV-agent-harness-of-three, the harness ADR.
- `CONTRIBUTING.md`, *Integration branches*, step 7, on what `nuc branch ready` rebases.
- `nuc explain review-binding`.
- `docs/adr/DEV-agents-merge-bound-green-branches.md`, rejected on 2026-12-30, whose clause 2
  made the report of `nuc sense review-binding` a condition of the merge: context for the
  maintainer's choice and for the new ADR.
- The skill `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: it proposes the ADR that makes a sensor a check, and the maintainer decides every
ADR (DEV-agent-harness-of-three, clause 1).
