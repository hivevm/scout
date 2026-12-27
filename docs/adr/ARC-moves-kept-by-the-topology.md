# ARC-moves-kept-by-the-topology: The topology keeps each endpoint's latest location and its moves as results of its own, and drops a move older than a retention of its own

- **Status:** 🟡 proposed
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-topology/`, the locations and moves of `crates/core-model/src/topology.rs`, their tables in `crates/adapter-sqlite/` and their store in `crates/adapter-memory/`, the inquiry and the Repository port of `crates/core-app/` and its contract tests, the routes of locations and moves in `crates/adapter-rest/`, the setting `move_retention_days` and the wiring of the topology in `crates/app/`

## Context

G-7 asks: when an endpoint appears at another switch port, VLAN, or address, the system shall
record the move with its time. ARC-links-derived-from-forwarding-tables places an endpoint at a
port. API-forwarding-and-resolution-entries gives each entry its VLAN. API-endpoints-by-learned-mac
lists the addresses resolved to its MAC address.

The maintainer decided on 2026-12-27 (point 4): moves are kept for a configurable time, default 90
days. The current location always stays.

The forces:

- [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md): a domain module derives without a clock.
  The age of a move needs a "now" that the module reads from its input.
- [API-derive-per-wave](API-derive-per-wave.md): each derivation derives the whole scope anew, from
  its observations and the module's own earlier results. The results are state.
- The repository prunes observations older than its retention, default 90 days, and keeps the
  lists in force. An endpoint that left every table loses the observations of its last location
  after that retention. A move derived anew from the stored observations alone would vanish with
  them, and the current location with it.
- [API-lists-in-force-by-order §7](API-lists-in-force-by-order.md): no rule of lists orders lists by
  `observed_at_ms`. The time of a move is a stamp of when a source saw it, not an order of lists.
- **Q-3**: a flap between two reads is no move. ARC-links-derived-from-forwarding-tables derives no
  link for an endpoint at two access ports, so it has no location to move to.
- **G-16**: every datum through the API.
- **Data protection**: the moves of an endpoint with their times can show where a person's device
  was. The specification's constraint speaks of passive sources. Question 14 of the spec asks the
  maintainer whether it covers moves. This ADR decides no part of it.

Question 6 of the spec was drafted with its recommendation, as the spec marks.

## Decision

We will keep each endpoint's latest location and its moves as results of the topology, and drop
a move older than its own retention.

**The location.**

1. The topology must give each device that a link of clause 5 of
   ARC-links-derived-from-forwarding-tables places a location. The location holds:
   - the forwarding device and its port of that link;
   - the VLAN of the entries that place it, where they name one VLAN, else none;
   - the addresses its device lists as resolved to its MAC addresses
     (API-endpoints-by-learned-mac §9);
   - the time it was first seen there, and its evidence.
2. The topology must keep each device's latest location from its earlier results, also where no
   link places the device now.
   - A latest location must never drop.

**The move.**

3. A derivation must record a move where a device's location differs from its latest location in
   one of these:
   - the forwarding device or its port;
   - its VLAN, where both are known;
   - an address that the latest location did not hold.
4. A move must hold the device, the latest location before, the location after, its time, and its
   evidence.
   - Its time is the earliest `observed_at_ms` of the observations that place the location after.
   - Its evidence is those observations.
5. A device without a location now must record no move. Its next location records one where it
   differs by clause 3.

**The retention.**

6. A derivation must drop each move whose time lies more than the retention before the newest
   `observed_at_ms` of the scope's observations.
   - The topology must take the retention as a parameter from `app`, not from a clock.
7. `scout serve` must read the retention from the setting `move_retention_days`.
   - Its default is 90 days.
   - It must lie within the bounds of `retention_days`.

**The stores and the API.**

8. `adapter-sqlite` must keep the locations and the moves in tables of their own, added by a new
   schema version.
   - `adapter-memory` must keep them under the same contract tests.
9. The REST adapter must list the locations and the moves by a scope, a device, and a page, for
   each role. This adds to clause 7 of API-rest-on-axum-with-tokens.

**Out of scope:**

- whether the data-protection constraint covers moves, which the maintainer decides in the
  specification;
- the moves of a device that no derived link places, such as one known by neighbour reports;
- a move between two VLANs of which one is not known;
- an alert on a move.

## Latitude

- The field names of a location and a move, and the paths of the two routes. They need no ADR.

## Alternatives considered

- **The retention of the observations as the one setting** (question 6 b) — one setting less.
  An operator could then not keep moves longer than observations, nor drop them sooner.
- **Moves derived anew from the stored history** (question 6 c) — no state of its own. The pruning
  of the observations would take the last location of an endpoint that left every table, against
  point 4.
- **A clock in the deriver, or a time the core passes in** — a clock breaks
  ARC-ports-and-adapters §9. A time the core passes in changes the derive input of every module.
  The newest observation of the scope is in the input already.
- **The inventory keeps the moves** — it does not know the uplinks, so it cannot tell an access
  port from an uplink.

## Sources / Prior art

- None outside the project. The forces are the project's ADRs above and point 4 of the
  maintainer's answers.

## Consequences

- Positive: an endpoint's move history outlasts the pruning of its observations, and its latest
  location never drops.
- Positive: no clock enters the topology. The same observations and earlier results give the same
  moves.
- Negative: a scope without new observations never ages its moves. Its newest observation stays
  the "now".
- Negative: the results grow by one location per endpoint and its moves within the retention.
- Follow-ups: the data-protection question of the spec; an alert on a move.

## Enforcement

The tests of `crates/mod-topology/tests/moves.rs`, from generated observations and devices, cite
this ADR with `Verifies: ARC-moves-kept-by-the-topology`:

- `an_endpoint_at_another_port_records_a_move_with_the_time_of_its_entry` (clauses 1, 3, 4);
- `an_endpoint_in_another_vlan_records_a_move` (clause 3);
- `an_endpoint_at_a_new_address_records_a_move` (clause 3);
- `an_endpoint_that_left_every_table_keeps_its_latest_location` (clauses 2, 5);
- `a_move_older_than_the_retention_drops_and_the_latest_location_stays` (clauses 2, 6);
- `an_endpoint_at_two_access_ports_records_no_move` (clause 5).

The contract tests of `core_app::repository_contract!` cite this ADR, against both adapters. They
store and list locations and moves (clause 8). A test of `adapter-sqlite` cites it. A database of
the schema version before opens, migrates, and keeps its results (clause 8). A test in
`crates/app/tests/serve.rs` cites it. It reads `move_retention_days` and refuses a value out of
bounds (clause 7). HTTP tests in `crates/app/tests/rest.rs` cite it. Each role lists the locations
and moves of a scope (clause 9).
