# Ticket: The prune deletes old moves and the latest locations left past the retention

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-7 and the
     specification's data protection constraint. Points 9, 12, 23, and 24 of the maintainer's
     answers. Round 2 of the review cut it out of ticket 07. Every value here is a documentation
     value. -->

## What to build

The repository's prune deletes, after the observations, each move older than the move retention
and each latest location whose stamp is older than the retention of the observations, both by the
clock it prunes observations with. It deletes no other result.

- The prune of `adapter-sqlite` takes the move retention beside the retention
  (clause 6 of ARC-moves-kept-by-the-topology). It deletes each move whose time lies more than the
  move retention before the time of the prune (clause 6).
- It deletes each latest location whose stamp, set by ticket 07, is older than the retention of
  the observations, and none without a stamp (clause 2).
- Until ticket 08, `app` passes 90 days as the move retention.
- The entries of `adapter-sqlite` and `app` in `docs/ARCHITECTURE.md` state the prune's two
  deletions of results, and that they extend clauses 8, 12, and 15 of API-derive-per-wave.

## Acceptance criteria

- [ ] Given a move retention of 90 days, a supplied clock, and a move at t, when the prune runs at
      t plus 91 days, then the move is deleted, and one at t plus 1 day stays:
      `a_prune_deletes_a_move_older_than_the_move_retention` of `crates/app/tests/sqlite.rs`.
- [ ] Given E placed by a list stored 200 days ago, a retention of 90 days, and a run after which
      no list places E, when the prune after that run runs, then E's latest location stays; when
      a prune runs 91 days later, then it is deleted:
      `a_prune_deletes_a_latest_location_left_longer_than_the_retention`.
- [ ] Given E still placed, however old its list, when the prune runs, then its latest location
      stays: `a_prune_keeps_the_latest_location_of_a_device_still_placed`.
- [ ] Given the prune tests of `crates/app/tests/sqlite.rs` that exist at `<base>`, they pass
      unchanged, so no other result is deleted.
- [ ] Given each new test, the line above it cites `Verifies: ARC-moves-kept-by-the-topology G-7`.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/adapter-sqlite/src/` (`prune`), `crates/app/src/` (the wiring of the prune),
  `crates/app/tests/sqlite.rs`, `docs/ARCHITECTURE.md`.
- `docs/adr/ARC-moves-kept-by-the-topology.md` clauses 2 and 6, *Consequences*;
  `docs/adr/API-derive-per-wave.md` clauses 7, 8, 12, and 15.
- `docs/SPECIFICATION.md`, *Constraints*, *Data protection*.
- Glossary: endpoint, location, move.
- The golden path: the prune of the observations and its tests in `sqlite.rs` with their
  supplied clock.
- The seam: the prune of the database through `app`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/07-an-endpoint-s-move-is-recorded-with-its-time.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 5, a search and `nuc gate` the last.
- The scope is two deletions of one method of one adapter and the value `app` passes it. It adds
  no schema version. A wrong result costs one revert, but a result it deleted in a database the
  session keeps stays deleted; the tests use databases of their own.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a move kept past its retention, a latest location deleted while placed
  or before its retention, or another result deleted. Criteria 1 and 2, seen to fail before the
  change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - the maintainer sent ARC-moves-kept-by-the-topology back or superseded it, or its text changed
    since the plan landed on `main` other than by its flip to accepted: the session does nothing
    else;
  - the prune has to delete another result than a move or a latest location;
  - an existing prune test has to change an assertion;
  - `nuc gate` is still red after three attempts at one cause.
