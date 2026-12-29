# Ticket: Q-3 says what the system keeps after an absence

<!-- Filed on 2026-12-29 by the design revision of the feature spec subject-data-lifetime. A
     drafted specification change (NUC-documents-are-fixed §2): a criterion the spec served
     states more than the system does and its tests decide. Only the maintainer lands it. -->

## What to build

The plan of `subject-data-lifetime` (#145) changed Q-3 and the data protection constraint of
`docs/SPECIFICATION.md`, Q-3 in the wording of the plan's review (point 6 (7) of the decisions on
the plan). The two now say different things:

- Q-3: "A failed query is no proof that a device is gone, but the system keeps nothing of a
  subject that has not answered for longer than the retention of the observations."
- The data protection constraint: "Nothing a subject's observations show, and nothing derived
  from them, is kept longer than twice the retention of the observations after the subject last
  answered, but a move, which is kept its own retention, and a correction by hand (G-13)."

The system does what the constraint says, by clauses 34 and 39 of
[API-subject-data-ends-after-absence](../../adr/API-subject-data-ends-after-absence.md). One
retention after a subject's last answer, the prune deletes its observations but its corrections
by hand, and the derivation after it drops what was derived from them. A correction by hand
stored under the subject stays, and the contract case
`a_correction_by_hand_shows_no_answer_of_the_subject_it_is_stored_under` holds it. The latest
location of an endpoint at a switch that ended turns left, and goes one retention later.

So Q-3 overstates in the quality goal that says the system must never overstate. Its *Measured
by* names no test of the end either, while one test of the end cites Q-3,
`a_silent_router_loses_its_resolved_addresses_at_the_end_of_its_subject` in
`crates/app/tests/sqlite.rs`.

The change, in the wording the maintainer took on 2026-12-29:

> A failed query is no proof that a device is gone. Of a subject that has not answered for
> longer than the retention of the observations, the system keeps only what the data
> protection constraint allows.

and *Measured by*:

> Measured by tests that every derived record of the test corpus carries evidence, that a subject
> silent past the retention leaves no list in force, and that a reachability question with a
> missing hop answers "unknown".

The change moves the basis of no accepted ADR: API-subject-data-ends-after-absence already
decides the bound the constraint states. Its *Context* restates Q-3 in the old words (the answer
on the specification and the force Q-3); an accepted ADR keeps them, and clauses 34 and 39 do not
rest on them.

## Acceptance criteria

- [ ] Given `docs/SPECIFICATION.md`, when Q-3 is read beside the data protection constraint,
  then the two state one bound, in the maintainer's wording.
- [ ] Given the tests that cite Q-3, when `nuc check` runs, then it passes, and each still
  decides what Q-3 states.
- [ ] Given the commit, when its message is read, then it names the accepted ADRs whose basis it
  moves, or says it moves none.

## Read first

- Touches: `docs/SPECIFICATION.md`.
- Q-3, G-17, and the data protection constraint of `docs/SPECIFICATION.md`.
- Clauses 34 and 39 of API-subject-data-ends-after-absence.
- NUC-documents-are-fixed §2.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the maintainer changes the specification (NUC-documents-are-fixed §2). The
maintainer took the wording above and lands the change alone; no agent session works this
ticket.
