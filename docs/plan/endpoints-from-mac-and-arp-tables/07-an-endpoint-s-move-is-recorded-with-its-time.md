# Ticket: An endpoint's move to another port, VLAN, or address is recorded with its time

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-7.
     Point 4 of the maintainer's answers; question 6 of step 2.1 is drafted with its
     recommendation. Question 14, whether the data-protection constraint covers moves, is open.
     Every value here is a documentation value. -->

## What to build

The topology keeps each endpoint's latest location and records a move when it changes, with the
time of the first observation that shows the new location. Moves older than the retention drop;
the latest location never does. Both stores keep them.

- `core-model`'s topology gains a location and a move, and `Derived` carries them beside the links
  (clauses 1, 4 of ARC-moves-kept-by-the-topology).
- `mod-topology` gives each device a link of an endpoint places its location (clause 1), keeps each
  device's latest location from its earlier results (clause 2), and records a move by clauses 3 to
  5.
- The topology takes the retention as a parameter from `app`, and drops a move older than it,
  measured back from the newest `observed_at_ms` of the scope (clause 6). Until ticket 08, `app`
  wires 90 days.
- `adapter-sqlite` keeps locations and moves in tables of their own, in schema version 9, with the
  step from version 8 carrying every result over; `adapter-memory` keeps them; the contract tests
  hold both (clause 8).
- The glossary gains *Location* and *Move*. The entries of `mod-topology`, `adapter-sqlite`, and
  `core-app` in `docs/ARCHITECTURE.md` state them.

## Acceptance criteria

- [ ] Given an endpoint E derived at A port 5 at time t1, and a later forwarding list of A that
      learned E at port 6 at time t2, when the topology derives from its earlier results, then
      E's latest location is A port 6, and one move from A port 5 to A port 6 at t2 names the
      entry: `an_endpoint_at_another_port_records_a_move_with_the_time_of_its_entry` of
      `crates/mod-topology/tests/moves.rs`.
- [ ] Given E at the same port in VLAN 10 and then in VLAN 20, then a move; from VLAN 10 to an
      unknown VLAN, none: `an_endpoint_in_another_vlan_records_a_move`.
- [ ] Given E that gains the resolved address `192.0.2.41` it did not hold, then a move:
      `an_endpoint_at_a_new_address_records_a_move`.
- [ ] Given E that left every forwarding list in force, then its latest location stays and no move
      is recorded: `an_endpoint_that_left_every_table_keeps_its_latest_location`.
- [ ] Given a retention of 90 days, a move at t, and a newest observation of the scope at t plus
      91 days, then the move drops and E's latest location stays:
      `a_move_older_than_the_retention_drops_and_the_latest_location_stays`.
- [ ] Given E learned at access ports of two switches, then no move:
      `an_endpoint_at_two_access_ports_records_no_move`.
- [ ] Given `core_app::repository_contract!`, then both adapters store and list the locations and
      moves of a scope by a device and a page: `locations_and_moves_are_stored_and_listed` of the
      contract tests.
- [ ] Given a database of schema version 8 with devices and links, when it opens, then it migrates
      to version 9 and keeps them: `a_database_of_version_8_migrates_and_keeps_its_results` of
      `crates/adapter-sqlite/tests/`.
- [ ] Given each new test, the line above it cites `Verifies: ARC-moves-kept-by-the-topology G-7`.
- [ ] Given the change, `git diff origin/main...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

## Read first

- Touches: `crates/core-model/src/topology.rs`, `crates/core-app/src/` (`Derived`, the Repository
  port and its contract tests), `crates/mod-topology/src/`, `crates/mod-topology/tests/moves.rs`,
  `crates/adapter-sqlite/src/`, `crates/adapter-sqlite/tests/`, `crates/adapter-memory/`,
  `crates/app/src/` (the wiring of the topology), `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`.
- `docs/adr/ARC-moves-kept-by-the-topology.md`, whole; `docs/adr/API-derive-per-wave.md` and
  `docs/adr/ARC-topology-derives-after-the-inventory.md` clauses 1, 4, 5.
- The spec, the bullet on data protection under *Implementation decisions*.
- Glossary: endpoint, link, stale.
- The golden path: the earlier results the topology and the inventory read back, and the step of
  `adapter-sqlite` to schema version 8 with its test.
- The seams: the topology's `Deriver`; the repository's contract tests.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/04-the-vlan-table-gives-each-entry-its-vlan.md
- docs/plan/endpoints-from-mac-and-arp-tables/06-a-mac-address-lists-its-resolved-addresses.md

## Mode

unattended once ARC-moves-kept-by-the-topology is accepted and the maintainer has answered
question 14 of the spec. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 9, a search and `nuc gate` the last.
- The scope is one result of the topology and its two stores, with one schema version. A wrong
  result costs one revert, and the migration test proves the step on a database of version 8.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a move where none happened, a lost location, or the migration test
  failing. Criteria 1, 4, and 5, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - ARC-moves-kept-by-the-topology is still proposed, or question 14 is unanswered: it does
    nothing else;
  - the answer to question 14 asks for more than this ticket builds, such as a switch per scope;
  - the migration loses a result of version 8;
  - an existing test of the links or the stores has to change an assertion;
  - `nuc gate` is still red after three attempts at one cause.
