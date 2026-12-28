# ARC-moves-kept-by-the-topology: The topology keeps each endpoint's latest location and its moves as results of its own, and the repository's prune drops a move older than a retention of its own

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-topology/`, the locations and moves of `crates/core-model/src/topology.rs`, their tables and their prune in `crates/adapter-sqlite/` and their store in `crates/adapter-memory/`, the inquiry and the Repository port of `crates/core-app/` and its contract tests, the routes of locations and moves in `crates/adapter-rest/`, the setting `move_retention_days`, the wiring of the topology, and the prune in `crates/app/`

## Context

G-7 asks: when an endpoint appears at another switch port, VLAN, or address, the system shall
record the move with its time. ARC-links-derived-from-forwarding-tables places an endpoint at a
port. API-forwarding-and-resolution-entries gives each entry its VLAN. API-endpoints-by-learned-mac
lists the addresses resolved to its MAC address.

The maintainer decided on 2026-12-27 (point 4): moves are kept for a configurable time, default 90
days. The current location always stays.

After the review of the plan, the maintainer decided on the same day:

- the specification's data protection constraint is extended: the MAC addresses, resolved
  addresses, locations, and moves of endpoints can be personal data. Moves are kept no longer
  than their retention, and the current location only while the device is seen (point 9). This
  narrows "always stays" of point 4;
- a latest location keeps an address that aged out of the resolution table while the endpoint
  stays at the same port. An aged entry alone makes no move (point 11);
- the retention counts by the repository's clock, the one it prunes observations with (point 12);
- question 6 of the spec takes its recommendation a for the results and the setting, with the
  measure of point 12 in place of its own.

After round 2 of the review, the maintainer decided on the same day:

- this ADR extends clauses 8, 12, and 15 of API-derive-per-wave and exempts moves and latest
  locations from them. The record's `Extends:` field names clauses of `NUC-` ADRs alone
  (NUC-base-is-fixed §1), so clause 6 names the three clauses in its text. The acceptance of
  this ADR is the maintainer's explicit yes. A backlog entry records it for the next
  normalization (point 23, which replaces point 20);
- a latest location stays for the retention, counted from when the device left it or was last
  seen there (point 24, which replaces point 21).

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
  was. The extended constraint bounds how long the moves and the location stay.
- A complete list is stored only where it changes
  ([API-lists-in-force-by-order §10](API-lists-in-force-by-order.md)). A scope whose lists do not
  change stores nothing new, also while runs go on, and a scope is derived only where a batch
  stored something ([API-derive-per-wave](API-derive-per-wave.md)). The prune runs after every
  run.
- [API-derive-per-wave](API-derive-per-wave.md) excludes the deletion of a result three times:
  - clause 8: pruning deletes no result;
  - clause 12: the repository returns the earlier results of a derive scope as it last committed
    them;
  - clause 15: an adapter must not delete or rebuild the results of a derive scope, and may only
    replace them in the unit of work of a derivation.

  The extended constraint moves their basis for moves and locations.

## Decision

We will keep each endpoint's latest location and its moves as results of the topology, and prune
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
   - A latest location must keep each address it held while its forwarding device and port stay,
     also where no resolution entry names the address now.
   - While a link places the device at its latest location, the evidence of that location is the
     observations in force that place it.
   - The topology must mark a latest location as placed while a link places its device there,
     and as left otherwise.
   - The repository must stamp a latest location when a derivation first stores it as left, from
     the clock of clause 7 of API-derive-per-wave. It must drop the stamp when a derivation
     stores it as placed again.
   - Each prune must delete each latest location whose stamp is older than the retention of the
     observations.
   - Nothing else must delete a latest location.

**The move.**

3. A derivation must record a move where a device's location differs from its latest location in
   one of these:
   - the forwarding device or its port;
   - its VLAN, where both are known;
   - an address that the latest location did not hold.
4. A move must hold the device, the latest location before, the location after, its time, and its
   evidence.
   - Its time is the earliest `observed_at_ms` of the observations in force that show what
     differs. They are the forwarding entries of the new port or VLAN, or the resolution entries
     of the new address.
   - Its evidence is those observations.
5. A device without a location now must record no move. Its next location records one where it
   differs by clause 3 from its latest location.
   - A device whose latest location a prune deleted records no move at its next location. That
     location becomes its latest location.

**The retention.**

6. Each prune must delete each move whose time lies more than the move retention before the time
   of the prune.
   - The repository must read that time from the clock it prunes observations with.
   - The move retention is a parameter of the prune, which `app` passes.
   - The topology must not drop a move.
   - The deletions of this clause and of clause 2 narrow clauses 8, 12, and 15 of
     API-derive-per-wave, which this ADR extends by these two exemptions. Under them pruning
     deletes no result, an adapter deletes no result, and the repository returns the earlier
     results as last committed. A prune must delete no other result.
7. `scout serve` must read the move retention from the setting `move_retention_days`.
   - Its default is 90 days.
   - Its value must lie within the bounds that `retention_days` allows for its own value. It may
     be larger or smaller than the value of `retention_days`.
   - `app` must pass it to each prune.

**The stores and the API.**

8. `adapter-sqlite` must keep the locations and the moves in tables of their own, added by a new
   schema version.
   - `adapter-memory` must keep them under the same contract tests.
9. The REST adapter must list the locations and the moves by a scope, a device, and a page, for
   each role. This adds to clause 7 of API-rest-on-axum-with-tokens.

**Out of scope:**

- the retention of an endpoint itself, which the extended constraint does not bound;
- the moves of a device that no derived link places, such as one known by neighbour reports;
- a move between two VLANs of which one is not known;
- an alert on a move.

## Latitude

- The field names of a location and a move, and the paths of the two routes. They need no ADR.

## Alternatives considered

- **The retention of the observations as the one setting** (question 6 b) — one setting less.
  An operator could then not keep moves longer than observations, nor drop them sooner.
- **Moves derived anew from the stored history** (question 6 c) — no state of its own. The pruning
  of the observations would take the last location of an endpoint that left every table, and every
  move with it, after the retention of the observations instead of the move retention.
- **The topology drops moves, measured back from the newest `observed_at_ms` of the scope** — the
  draft of the plan, without a clock in the module. A scope whose lists do not change stores
  nothing new, also while runs go on, so it never ages its moves. A quiet network keeps a move for
  a year under `move_retention_days = 90`, against the extended constraint. A collector whose clock
  runs ahead drops moves that are in time. Point 12 rejects it.
- **A clock in the deriver, or a time the core passes in** — a clock breaks
  ARC-ports-and-adapters §9. A time the core passes in changes the derive input of every module.
  A scope is derived only where a batch stored something, so a quiet scope would not age either.
- **The latest location kept for ever** — point 4 as first answered. Point 9 bounds it to while
  the device is seen.
- **The latest location kept while the repository stores an observation of its evidence** — the
  reading of point 21, which point 24 replaces. A complete list is stored only where it changes,
  and the prune keeps the latest stored state however old. A switch whose table did not change for
  longer than the retention would lose the latest location of an endpoint at the first prune after
  it left. Its next location would record no move. The bound would range from at once to the
  retention, by the chance of when a table last changed.
- **A new ADR that supersedes API-derive-per-wave** — the cleaner record. It restates 21 clauses
  to change two bullets, and it moves every `Verifies:` citation of that ADR in `crates/`. Point
  23 takes the extension instead, and the next normalization folds the two.
- **The latest location dropped once no list in force places it** — the narrowest reading of "while
  the device is seen". A forwarding entry ages out within minutes on most switches. An endpoint
  idle over a night would lose its location, and a move across an absence would never be
  recorded. G-7 would lose most moves. Clause 2 keeps it for the retention after its device left
  it.
- **The inventory keeps the moves** — it does not know the uplinks, so it cannot tell an access
  port from an uplink.

## Sources / Prior art

- None outside the project. The forces are the project's ADRs above and points 4, 9, 11, 12, 23,
  and 24 of the maintainer's answers.

## Consequences

- Positive: an endpoint's move history outlasts the pruning of its observations, within the move
  retention. Its latest location stays for the retention after its device left it, however long
  its table did not change before.
- Positive: no clock enters the topology. The same observations and earlier results give the same
  moves. The prune holds the retention in a quiet network too, since it runs after every run.
- Negative: the prune deletes results, which clauses 8, 12, and 15 of API-derive-per-wave exclude.
  This ADR extends them for moves and latest locations alone (clause 6). The maintainer decided it
  on 2026-12-27 (point 23), and the acceptance of this ADR is the explicit yes. The backlog holds
  the fold of the two ADRs at the next normalization.
- Negative: a move's time is the stamp of its source, the prune's time the repository's clock. A
  collector whose clock runs behind ages its moves sooner.
- Negative: an endpoint that left every table for longer than the retention, counted from the
  first derivation that stored its latest location as left, loses its latest location. Its next
  location records no move.
- Negative: a latest location stays placed for as long as a list in force places its device. A
  switch that is silent, or that is no longer asked, keeps its lists in force
  (API-lists-in-force-by-order §8). An endpoint last learned there stays placed and gets no stamp,
  and no prune deletes its latest location, however long ago the switch last answered. The stale
  derived link shows the same port for as long. The retention of clause 2 does not bound this
  case.
- Negative: an endpoint that goes from address X to Y and back to X records one move, since the
  latest location still holds X.
- Negative: a latest location gathers every address its device held at that port, for as long as
  the port stays.
- Negative: the prune runs after a run alone. A server that runs nothing keeps a move past its
  retention until the next run. "Moves are kept no longer than their retention" holds only while
  runs go on.
- Negative: the results grow by one location per endpoint and its moves within the retention.
- Follow-ups: an alert on a move; how the lists of a subject that stays silent or is no longer
  asked end, which bounds the case of a latest location at a silent switch.

## Enforcement

The tests of `crates/mod-topology/tests/moves.rs`, from generated observations and devices, cite
this ADR with `Verifies: ARC-moves-kept-by-the-topology`:

- `an_endpoint_at_another_port_records_a_move_with_the_time_of_its_entry` (clauses 1, 3, 4);
- `an_endpoint_in_another_vlan_records_a_move` (clause 3);
- `an_endpoint_at_a_new_address_records_a_move` (clauses 3, 4), with the time of the resolution
  entry;
- `an_address_that_leaves_and_returns_records_no_move` (clauses 2, 3);
- `an_endpoint_that_left_every_table_keeps_its_latest_location` (clauses 2, 5), marked left;
- `a_latest_location_placed_again_is_marked_placed` (clause 2);
- `an_endpoint_at_two_access_ports_records_no_move` (clause 5).

The prune tests of `crates/app/tests/sqlite.rs`, with a supplied clock, cite this ADR:

- `a_prune_deletes_a_move_older_than_the_move_retention` (clause 6);
- `a_prune_deletes_a_latest_location_left_longer_than_the_retention` (clause 2);
- `a_prune_keeps_the_latest_location_of_a_device_still_placed` (clause 2), however old its list.

The contract tests of `core_app::repository_contract!` cite this ADR, against both adapters. They
store and list locations and moves (clause 8). The contract test of `core_app::clock_contract!`
cites this ADR, against both adapters, with a clock the case sets. It stamps a latest location
when it is first stored as left. It keeps that stamp while it stays left, and drops it when it is
stored as placed (clause 2). A test of `adapter-sqlite` cites it. A database of
the schema version before opens, migrates, and keeps its results (clause 8). A test in
`crates/app/tests/serve.rs` cites it. It reads `move_retention_days`, refuses a value out of
bounds, and passes it to the prune (clause 7). HTTP tests in `crates/app/tests/rest.rs` cite it.
Each role lists the locations and moves of a scope (clause 9).
