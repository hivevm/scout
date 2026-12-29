# Ticket: The derivation after a prune derives every marked scope, by one path

<!-- Filed on 2026-12-29 by the design revision of the feature spec subject-data-lifetime. A
     candidate of the survey: logic written a second time. Made from the backlog entry
     "Two readings of the derivation after a prune stand in no document", which this commit
     deletes. The maintainer said yes to this ticket on 2026-12-29
     (NUC-large-work-is-planned §8). -->

## What to build

Clause 35 of [API-subject-data-ends-after-absence](../../adr/API-subject-data-ends-after-absence.md)
says that after each prune `app` runs, `app` derives each scope that the prune marked, once the
prune has committed. A derivation that fails there leaves its scope marked, and `app` logs that
failure as it logs a prune that failed.

`app` runs that sequence in two places, written twice:

- `After::run` in `crates/app/src/run.rs`, after each run of the server: it logs a prune that
  failed, and a derivation that failed after it;
- `App::prune` in `crates/app/src/lib.rs`, which only tests call: it returns a prune that failed
  as its error, and logs only a derivation that fails.

Both call `derive_every_marked` (`crates/core-app/src/core.rs`), which derives the marked scopes
in the order of their names and stops at the first that fails. The scopes after it stay marked,
and while the first fails again, no prune derives them.

Round 1 of the review of ticket 01 accepted both readings for that ticket (its questions 1 and 4,
finding 5), and recommended to name the first in the ADR at its acceptance. The acceptance took
the ADR as it stood, so neither reading stands in the ADR. The whole-branch review asked again
(question 1), and #147 filed the backlog entry this ticket replaces. The architecture overview
states both readings since the design revision of 2026-12-29.

After this ticket the code follows the clause, and no reading is left to record:

- `app` runs the prune and the derivation after it by one function, which the driver and
  `App::prune` both call;
- the derivation after a prune derives every marked scope, also after one that fails, and `app`
  logs each failure; `App::prune` logs a prune that failed as the driver does, and still returns
  it;
- the overview's paragraph on the prune states the one path and drops the two readings.

## Acceptance criteria

- [ ] Given two marked scopes, of which the first by name fails to derive, when a prune runs
  through `App::prune`, then the second is derived and unmarked, the first stays marked, and the
  log holds the failure of the first.
- [ ] Given the same, when a run of the server completes and its driver prunes, then the same
  holds, seen through the parts' log.
- [ ] Given `git grep -n derive_every_marked -- crates/app/src`, when it runs, then it prints
  the start's call and at most one more, in the one function that the driver and `App::prune`
  both call; the hand-off names that function.
- [ ] Given a start of the server with a marked scope that fails to derive, when `App::open`
  runs, then it still fails to start, as today.
- [ ] Given `docs/ARCHITECTURE.md`, when the paragraph on the prune is read, then it names no
  difference between the driver and `App::prune`, and no scope left underived after a failing
  one.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass. The tests that cite
  clause 35 pass, each change to one named with its reason.

## Read first

- Touches: `crates/app/src/lib.rs`, `crates/app/src/run.rs`, `crates/core-app/src/core.rs`,
  `crates/app/tests/derive_per_wave.rs`, `docs/ARCHITECTURE.md`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  clauses 5 and 35 of API-subject-data-ends-after-absence, and ARC-synchronous-core.
- The test `a_derivation_after_a_prune_that_fails_leaves_its_scope_marked_and_is_logged_once` in
  `crates/app/tests/derive_per_wave.rs`, the seam the new tests copy.
- The hand-off of #147: `git log -1 --format=%B c9ab131^2`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the readings were accepted by the maintainer for ticket 01, and this ticket
replaces them; the maintainer said yes to that on 2026-12-29. How the failures of several
scopes leave the core, which has no log, is open, and the session settles it with the
maintainer.
