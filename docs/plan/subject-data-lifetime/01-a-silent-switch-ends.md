# Ticket: A silent switch ends, and its endpoints with it

<!-- Cut from docs/plan/subject-data-lifetime/spec.md on 2026-12-28. The tracer bullet: it
     implements API-subject-data-ends-after-absence and takes the backlog entry on a latest
     location at a switch that stays silent. Every value here is a documentation value. -->

## What to build

A switch that stops answering for good leaves Scout one retention after it last answered, and
the endpoints it learned go with it. This implements the proposed ADR
API-subject-data-ends-after-absence, clauses 8 and 32 to 36, through every layer:

- The repository keeps each subject's last answer, set from each batch, also one that stores
  nothing (clause 33). A new schema version of `adapter-sqlite` holds it; the step stamps every
  subject with a stored observation other than a correction by hand with the time of the step
  (clause 36).
- Each prune ends each subject whose last answer is older than the retention: it deletes the
  subject's observations, but a correction by hand, and its last answer, and marks the scope in
  its transaction (clauses 8 and 34).
- `app` derives each scope a prune marked, right after the prune (clause 35).
- The memory adapter follows the contract, or its contract cases name why it has no prune, as
  today.
- `docs/ARCHITECTURE.md` states the end of a subject in the repository, the prune, and the
  topology, and drops the limit that a silent switch keeps its endpoints' stale links and latest
  locations without a bound. The glossary entry *Stale* says a stale link lives until its subject
  ends. The module documentation of `adapter-sqlite` and of the prune in `app` states the end.

## Acceptance criteria

- [ ] Given a batch that holds an observation of a subject that shows an answer, and stores
      nothing because the lists in force do not change, when it is appended, then the subject's
      last answer is the batch's stamp. A case of the repository contract cites
      `Verifies: API-subject-data-ends-after-absence` (clauses 31 and 33).
- [ ] Given a subject with a last answer, when a batch appends that holds the subject's failures
      alone, then its last answer is as it was (clause 33).
- [ ] Given a subject whose last answer is older than the retention, when the prune runs, then
      every observation of the subject and its last answer are gone, and the scope is marked
      (clauses 8 and 34).
- [ ] Given a correction by hand stored longer ago than the retention, and no other observation
      of its subject, when the prune runs, then the correction stays and its scope is not marked
      (clauses 33 and 34).
- [ ] Given a subject whose last answer lies within the retention and whose lists in force are
      older than it, when the prune runs, then its lists in force stay (clauses 8 and 32).
- [ ] Given a database at the schema version before this ticket with stored observations, when
      the adapter opens it with a supplied clock, then the last answer of each subject with a
      stored observation other than a correction by hand is the time of the step, and the
      results and the marks carry over (clauses 9 and 36).
- [ ] Given a scope that a prune marked, when a prune of `app` has committed, the one after a
      run or the one `App::prune` runs, then `app` derives the scope. Given that derivation
      fails, then the scope stays marked and the failure is logged once, as a prune that failed
      is (clause 35).
- [ ] Given endpoint E learned at switch A port 5 in a run on SQLite with a supplied clock, and A
      silent in each later run, when the clock passes the retention after A's last answer and a
      run completes, then A and E are gone from the devices, the link A port 5 to E is gone, and
      E's latest location is left and stamped. When the clock passes another retention and a run
      completes, then E's latest location is gone. One test in `crates/app/tests/` cites the ADR
      (clauses 34, 35, 37, and 39).
- [ ] Given A silent for less than the retention, when a run completes, then A, E, the stale
      link, and E's placed latest location stay, as the test of a silent agent that leaves its
      links stale holds today (G-17).
- [ ] Given the change, `nuc gate` passes on every commit.

## Read first

- Touches: `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-memory/src/lib.rs`,
  `crates/core-app/src/contract.rs`, `crates/core-app/src/ports.rs`, `crates/core-model/`,
  `crates/app/src/lib.rs`, `crates/app/src/run.rs`, `crates/app/tests/sqlite.rs`,
  `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`.
- `docs/adr/API-subject-data-ends-after-absence.md`: *Decision* clauses 7, 8, 9, 31 to 39, the
  section *Decided beyond the maintainer's answers*, *Latitude*, and *Enforcement*.
- `docs/adr/ARC-protobuf-schemas.md`, clause 5: the repository reads whether an observation
  shows an answer from its kind and its subject alone, and decodes no payload.
- `docs/adr/ARC-moves-kept-by-the-topology.md`, clause 2: the stamp of a latest location left.
- The glossary: *Subject*, *Stale*, *Last answer*, *Location*.
- The golden path: the step to schema version 9 in `crates/adapter-sqlite/src/lib.rs`, which is
  one SQL string of `MIGRATIONS`. The step of clause 36 is the first that SQL alone cannot write:
  it needs the clock and the subject of each stored observation, and only the decoded envelope
  holds the subject (the `key` column is the encoded scope, subject, and kind). Then the tests
  of the prune after a run in `crates/app/tests/sqlite.rs`, such as the one that deletes a latest
  location left longer than the retention; the test of a silent agent in
  `crates/app/tests/run.rs`.
- The seams: the repository contract of `core-app`, which both adapters run, and `app` on SQLite
  with a supplied clock.
- The existing tests this ticket may change, each with its reason in the hand-off (AGENTS.md
  section 5). They prune with a retention of zero and are the first candidates: the cases
  `pruning_keeps_the_lists_in_force` and
  `pruning_keeps_a_merge_by_hand_that_waits_for_its_other_side` of the repository contract
  (`crates/core-app/src/contract.rs`), and
  `a_prune_keeps_the_latest_location_of_a_device_still_placed` in `crates/app/tests/sqlite.rs`.

## Blocked by

- None (can start immediately)

## Mode

with the human. It implements a new ADR, so the session works with the maintainer
([NUC-decisions-are-proposed-then-accepted §4](../../adr/NUC-decisions-are-proposed-then-accepted.md)).
The ADR stays proposed; ticket 03 is its acceptance. Stop: the session hands off where a clause
of the ADR proves wrong or unclear against the code, where an existing test must change in a way
the ADR does not explain, or where `nuc gate` is still red after three attempts at one cause.
