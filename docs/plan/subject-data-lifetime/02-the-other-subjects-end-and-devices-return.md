# Ticket: A renumbered stack, a silent router, and a device that comes back

<!-- Cut from docs/plan/subject-data-lifetime/spec.md on 2026-12-28. It holds the other cases of
     API-subject-data-ends-after-absence as acceptance, and closes the record. It takes the
     backlog entries on a subject no longer asked and on an endpoint no longer seen. Every value
     here is a documentation value. -->

## What to build

The end of a subject from ticket 01 serves every case the spec names, and the record says so.
This is mostly tests through the seams that exist. Where a test shows a rule that does not hold,
the session fixes it only where the ADR's clause says what to do.

- A renumbered stack lists its current members once its old address's subject has ended.
- A router that stopped answering loses its resolved addresses at the end of its subjects.
- A queried device of which no observation read into a sighting is stored leaves the inventory.
  Back again, it gets the same identifier and a new time first seen (clause 37).
- A merge or a split by hand that names a device that left waits, and applies when it is back:
  in the first derivation where it names identifiers, at the latest in the second where a merge
  names devices that both left. A merge that names devices does not join a side that left while
  its merged device stayed. A split that names devices does not keep apart a side that left. The
  Negative of the ADR states both limits (clause 38).
- An address that is no longer asked stops keeping its device from turning silent.
- The record closes:
  - the known limits of the spec endpoints-from-mac-and-arp-tables on a switch that stays silent
    and on an endpoint never removed are corrected, as far as that spec is still open;
  - `docs/ARCHITECTURE.md` states removal and return in the inventory, where ticket 01 left it
    out;
  - the narrowed backlog entry on a renumbered subject is checked against what the tests show.

## Acceptance criteria

- [ ] Given a stack asked at address A that lists S1, S2, and S3, then asked at address B that
      lists S1, S2, and S4, and A no longer asked, when the retention after A's last answer
      passes and a prune and its derivation run, then the device lists S1, S2, and S4, and keeps
      its identifier. The test cites `Verifies: API-subject-data-ends-after-absence` and G-17
      (clauses 32 and 34). The test of `mod-inventory` that a complete list replaces only the
      list of its own subject stays unchanged.
- [ ] Given a router whose resolution entries resolve address X to endpoint E's MAC address, and
      the router silent, when the retention after its last answer passes and a prune and its
      derivation run, then no device lists X (clause 34).
- [ ] Given a device that leaves the inventory by the end of its one subject, when it answers
      again with the same engine ID, then it has the identifier it had, a time first seen at its
      return, and no alias (clause 37).
- [ ] Given a merge by hand whose sides name identifiers, and the subject of one side ended,
      when a derivation runs, then the merge waits; when that side answers again, the merge
      joins it in the first derivation (clause 38).
- [ ] Given a merge by hand whose sides name devices, and both devices gone by the end of their
      subjects, when both answer again, then the merge joins them at the latest in the second
      derivation (clause 38).
- [ ] Given a split by hand whose side names identifiers of a device that left, when the device
      answers again, then the split keeps the two sides apart in the first derivation
      (clause 38).
- [ ] Given a device that answered at address A and B, and A no longer asked, when the
      retention after A's last answer passes and B then turns silent, then the device counts as
      silent and its links turn stale (clauses 27 and 34).
- [ ] Given the record, the known limits named above, `docs/ARCHITECTURE.md`, and the backlog
      entry on a renumbered subject state what the tests show, and no text names a silent switch
      or an endpoint as kept without a bound.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md`
      shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/app/tests/`, `crates/mod-inventory/tests/identity.rs`,
  `crates/mod-inventory/tests/lists.rs`, `crates/mod-topology/tests/`, `docs/ARCHITECTURE.md`,
  `docs/plan/endpoints-from-mac-and-arp-tables/spec.md` *Known limits*, and the backlog entry on
  a renumbered subject.
- `docs/adr/API-subject-data-ends-after-absence.md`: *Decision* clauses 27, 32, 34, 37, and 38,
  and *Enforcement*.
- `docs/adr/API-devices-merge-by-identifier-strength.md`: clauses 12 to 14 and 19.
- The glossary: *Subject*, *Last answer*, *Endpoint*, *Resolution entry*.
- The golden path: the end-to-end test of ticket 01 in `crates/app/tests/`; the test of
  `mod-inventory` that a stored merge by hand joins the device of its other side once it
  appears.
- The seams: `app` on SQLite with a supplied clock, where a prune is needed; the derivation of
  `mod-inventory` from generated observations, where it is not.

## Blocked by

- docs/plan/subject-data-lifetime/01-a-silent-switch-ends.md

## Mode

unattended, by
[NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md):

- A test decides each criterion but the one on the record, which the review reads.
- Its scope is isolated to tests and documents, and a wrong result costs one revert.
- It touches no ADR, no specification, and no credential code, and it counts as one of the three
  open tickets of the harness ADR.
- A wrong result shows as a red test or in the review; it is undone by reverting the branch.
  The tests that cite the clauses prove it right.
- Stop: the session hands off where a criterion needs a change of production code that no
  clause of the ADR decides, where the spec endpoints-from-mac-and-arp-tables is already closed
  or its ticket 11 holds the limits, where an existing test must change, or where `nuc gate` is
  still red after three attempts at one cause.
