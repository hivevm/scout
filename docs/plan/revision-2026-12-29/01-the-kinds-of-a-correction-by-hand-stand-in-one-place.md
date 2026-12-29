# Ticket: The kinds of a correction by hand stand in one place

<!-- Filed on 2026-12-29 by the design revision of the feature spec subject-data-lifetime. A
     candidate of the survey: a concept spread over several files that belongs in one. Its
     evidence is two must-fix findings of the review of ticket 01 of that spec, in two rounds. -->

## What to build

A correction by hand is a class of observations that clauses 33, 34, and 36 of
[API-subject-data-ends-after-absence](../../adr/API-subject-data-ends-after-absence.md) treat
apart: it shows no answer, and no end deletes it. Two kinds make up the class today,
`inventory.correction/1` (a merge or a split by hand) and `topology.correction/1` (a link set by
hand, [ARC-hand-set-links-are-corrections](../../adr/ARC-hand-set-links-are-corrections.md)).
`core-model/src/kinds.rs` names each kind but not the class. The class stands only in the private
function `by_hand` of `crates/adapter-sqlite/src/lib.rs`.

The review of ticket 01 found the cost of that twice:

- round 1, must fix 1: the three places of `adapter-sqlite` read "a correction by hand" as
  `inventory.correction/1` alone, so a link set by hand ended like an answer;
- round 2, must fix 1: with the exemption taken out of `answered`, every test of the workspace
  still passed, since no case stored a correction under the subject of an answer.

A third kind of correction by hand would have to be found and added by hand in the adapter, with
no test to fail where it is not.

After this ticket, `core-model` names the class beside the kinds: one list of the kinds of a
correction by hand, and one predicate on an observation that reads it. `adapter-sqlite` uses that
predicate at its three places and keeps no list of its own. A test of `core-model` holds that each
kind of `kinds.rs` whose name ends in `.correction` is in the list, so that a new kind of
correction fails the suite until it is placed in the class or the test names why not.

No behaviour changes: the same two kinds stay the class.

## Acceptance criteria

- [ ] Given `core-model`, when a test reads every kind constant of `kinds.rs`, then each whose
  name ends in `.correction` is in the list of the kinds of a correction by hand, and the list
  holds no other kind.
- [ ] Given that test, when a kind `("example.correction", 1)` is added to `kinds.rs` and not to
  the list, then the test fails; the hand-off shows it.
- [ ] Given `crates/adapter-sqlite/src/lib.rs`, when `git grep -n CORRECTION` runs on it, then it
  prints no line: the adapter reads the class through the predicate of
  `core-model`.
- [ ] Given the repository contract, when it runs on both adapters, then the cases
  `a_link_set_by_hand_alone_outlasts_the_prune_and_marks_nothing` and
  `a_correction_by_hand_shows_no_answer_of_the_subject_it_is_stored_under` pass unchanged.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-model/src/kinds.rs`, `crates/core-model/src/lists.rs`,
  `crates/core-model/tests/`, `crates/adapter-sqlite/src/lib.rs`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  clauses 33, 34, and 36 of API-subject-data-ends-after-absence, and
  ARC-hand-set-links-are-corrections.
- The glossary: *Correction by hand*.
- `docs/CONVENTIONS.md`: "A test tells apart what its rule tells apart".
- The golden path: `Observation::is` in `crates/core-model/src/lists.rs`, and `by_hand` in
  `crates/adapter-sqlite/src/lib.rs`, which this ticket moves.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- Tests and `git grep` decide the criteria, and `nuc gate` decides the rest.
- The scope is `core-model` and one adapter. No ADR, no interface of a port, and no stored
  format changes, so a wrong result costs one revert.
- It touches no credential code and nothing else DEV-agent-harness-of-three keeps with the
  human, and it is one ticket under the cap of three.
- A wrong result is noticed by the two contract cases of criterion 4, which fail where a
  kind leaves the class. The test of criterion 2, seen to fail, proves the new test right.
- The stop: where a kind ending in `.correction` turns out not to be a correction by hand, or the
  move would change a port of `core-app`, or two attempts at `nuc gate` fail, the session leaves
  its state in this ticket and hands off.
