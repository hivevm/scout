# Ticket: An endpoint's move to another port, VLAN, or address is recorded with its time

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-7.
     Points 4, 9, 11, 12, and 24 of the maintainer's answers; the maintainer decided question 6 of
     step 2.1 on 2026-12-27 by its recommendation a. Round 2 of the review cut the prune out into
     ticket 13. Every value here is a documentation value. -->

## What to build

The topology keeps each endpoint's latest location and records a move when it changes, with the
time of the observations that show what differs. It marks a latest location placed or left, and
the repository stamps it when it is first stored as left. Both stores keep them. Ticket 13 prunes
them.

- `core-model`'s topology gains a location and a move, and `Derived` carries them beside the links
  (clauses 1, 4 of ARC-moves-kept-by-the-topology).
- `mod-topology` gives each device a link of an endpoint places its location (clause 1), keeps each
  device's latest location from its earlier results, with each address it held while its port
  stays (clause 2), marks it placed while a link places its device there and left otherwise
  (clause 2), and records a move by clauses 3 to 5. It drops no move.
- `adapter-sqlite` keeps locations and moves in tables of their own, in schema version 9, with the
  step from version 8 carrying every result over; `adapter-memory` keeps them; the contract tests
  hold both (clause 8). Each store stamps a latest location when a derivation first stores it as
  left, from the clock it stamps observations with, keeps the stamp while it stays left, and
  drops it when it is stored as placed again (clause 2).
- The glossary gains *Location* and *Move*. The entries of `mod-topology`, `adapter-sqlite`, and
  `core-app` in `docs/ARCHITECTURE.md` state them. The entry of `mod-topology` names the known
  limit: an endpoint last learned at a switch that stays silent or is no longer asked keeps its
  stale link and its latest location without a bound.

## Acceptance criteria

- [ ] Given an endpoint E derived at A port 5 at time t1, and a later forwarding list of A that
      learned E at port 6 at time t2, when the topology derives from its earlier results, then
      E's latest location is A port 6, and one move from A port 5 to A port 6 at t2 names the
      entry: `an_endpoint_at_another_port_records_a_move_with_the_time_of_its_entry` of
      `crates/mod-topology/tests/moves.rs`.
- [ ] Given E at the same port in VLAN 10 and then in VLAN 20, then a move; from VLAN 10 to an
      unknown VLAN, none: `an_endpoint_in_another_vlan_records_a_move`.
- [ ] Given E at A port 5 in a forwarding list stored at t1, unchanged since, and a resolution
      entry stored at t2 that resolves the address `192.0.2.41` E did not hold, then a move at t2,
      the time of the resolution entry, not t1: `an_endpoint_at_a_new_address_records_a_move`.
- [ ] Given E whose resolved address leaves the resolution list in force and returns, while E
      stays at A port 5, then no move, and the latest location keeps the address throughout:
      `an_address_that_leaves_and_returns_records_no_move`.
- [ ] Given E that left every forwarding list in force, then its latest location stays, marked
      left, and no move is recorded: `an_endpoint_that_left_every_table_keeps_its_latest_location`.
- [ ] Given E's latest location marked left, when a list places E there again, then it is marked
      placed and no move is recorded: `a_latest_location_placed_again_is_marked_placed`.
- [ ] Given E learned at access ports of two switches, then no move:
      `an_endpoint_at_two_access_ports_records_no_move`.
- [ ] Given `core_app::repository_contract!`, then both adapters store and list the locations and
      moves of a scope by a device and a page: `locations_and_moves_are_stored_and_listed` of the
      contract tests.
- [ ] Given a supplied clock at t1 and a latest location first stored as left at t1, when it is
      stored as left again at t2, then its stamp stays t1; when it is stored as placed, then it
      has no stamp: `a_latest_location_is_stamped_when_first_left` of the contract tests.
- [ ] Given a database of schema version 8 with devices and links, when it opens, then it migrates
      to version 9 and keeps them: `a_database_of_version_8_migrates_and_keeps_its_results` of
      `crates/adapter-sqlite/tests/`.
- [ ] Given each new test, the line above it cites `Verifies: ARC-moves-kept-by-the-topology G-7`.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/core-model/src/topology.rs`, `crates/core-app/src/` (`Derived`, the Repository
  port and its contract tests), `crates/mod-topology/src/`, `crates/mod-topology/tests/moves.rs`,
  `crates/adapter-sqlite/src/` (the tables and the stamp), `crates/adapter-sqlite/tests/`,
  `crates/adapter-memory/`, `crates/app/src/` (the wiring of the topology), `docs/ARCHITECTURE.md`,
  `docs/GLOSSARY.md`.
- `docs/adr/ARC-moves-kept-by-the-topology.md`, whole; `docs/adr/API-derive-per-wave.md` clauses 7,
  8, 9, 12, and 15, and `docs/adr/ARC-topology-derives-after-the-inventory.md` clauses 1, 4, 5.
- `docs/SPECIFICATION.md`, *Constraints*, *Data protection*; the spec, the bullet on data
  protection under *Implementation decisions*.
- Glossary: endpoint, link, stale.
- The golden path: the earlier results the topology and the inventory read back, the step of
  `adapter-sqlite` to schema version 8 with its test, and the stamp of an observation from the
  supplied clock.
- The seams: the topology's `Deriver`; the repository's contract tests.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/04-the-vlan-table-gives-each-entry-its-vlan.md
- docs/plan/endpoints-from-mac-and-arp-tables/12-a-device-lists-its-resolved-addresses.md

## Mode

unattended. The flip of ARC-moves-kept-by-the-topology to accepted follows this ticket
(point 31). The maintainer answered question 14
on 2026-12-27 by the change of the specification's data protection constraint (point 9), which
lands with the plan's pull request. The conditions of NUC-large-work-is-planned §10, each
answered:

- Tests decide criteria 1 to 11, a search and `nuc gate` the last.
- The scope is one result of the topology with its mark and stamp, and its two stores with one
  schema version. The step to schema version 9 only adds tables. Code of version 8
  refuses a database of version 9 (API-derive-per-wave §9), so a revert alone does not undo a
  database that already migrated. Such a database is undone by the copy of its file from before
  the first start of version 9. The tests use databases of their own, so an unattended session
  migrates no database it keeps. The migration test proves the step on a database of version 8.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a move where none happened, a lost location, a stamp that moves while
  the location stays left, or the migration test failing. Criteria 1, 3, 4, and 9, seen to fail
  before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - the maintainer sent ARC-moves-kept-by-the-topology back or superseded it, or its text changed
    since the plan landed on `main` other than by its flip to accepted: the session does nothing
    else;
  - a store has to delete a result;
  - the migration loses a result of version 8;
  - an existing test of the links, the stores, or the prune has to change an assertion;
  - `nuc gate` is still red after three attempts at one cause.
