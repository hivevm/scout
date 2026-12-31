# Spec: A queried device's VLANs, trunks, aggregates, and spanning tree

<!-- Planned on 2026-12-30 for G-11. The maintainer answered the ten questions of the plan the same
     day, each by its recommendation: record and serve, no use in the topology (1); a trunk is a
     port with a tagged VLAN, its native VLAN its PVID (2); one ADR supersedes the reading clauses
     of the forwarding and resolution entries (3); four new kinds under inventory. (4); aggregates
     from IEEE8023-LAG-MIB, else the stack table (5); a pre-approved pattern for the store of the
     device (6); the core says spanning tree, the protocol names join the names the architecture
     test forbids there (7); G-11 stays as written, its limits named (8); a walk of the real device
     before ticket 01 and a recording after ticket 04, by the dispatcher (9); one load test over
     the existing generated network after the tickets (10). Every value here is a documentation
     value. -->

## Problem

An operator looks at a switch in Scout and sees its interfaces, its neighbours, and the endpoints
it learned. The operator cannot see how the switch is configured at layer 2:

- which VLANs the switch carries, by number and name;
- which ports carry several VLANs tagged, the trunks, and which VLAN each gives its untagged
  frames;
- which ports are bundled into an aggregate, and toward which partner;
- whether the spanning tree is on, which bridge is its root, and which ports it blocks.

G-11 asks for exactly this. Today Scout reads of a switch only its forwarding table, the map of
its bridge ports to interfaces, and the VLAN of each forwarding entry. It reads the map and the
VLANs only where the forwarding table has a row, so an idle switch whose table is empty shows
nothing of its VLANs at all.

## Solution

When Scout queries a device, it records the device's VLANs, the VLAN membership and native VLAN
of each bridge port, each port's aggregate with its partner, and the device's spanning tree with
the state of each port. The operator finds them with the device, in the inventory and through the
API:

- each VLAN with its number, its name, and whether it is permanent, learned dynamically, or only
  configured;
- each bridge port with its interface, its tagged and untagged VLANs, its native VLAN, whether it
  is a trunk, and its spanning tree state;
- each aggregate by its interface, with its member ports and the partner system each names;
- the spanning tree's version, the bridge's priority, the root, the root port, and the cost to
  the root.

Each is a complete list where the device's tables were read to their end, as every list of Scout
is. A table cut off adds and removes nothing (G-17). Scout reads them from the standard MIBs
alone. It reads them also where the forwarding table is empty.

## Existing behaviour

- **What changes.**
  - The reader reads the bridge port map and the current VLAN table where any table of the bridge
    has a row: a forwarding table, the static VLAN table, or the spanning tree port table. Today
    it reads them only where a forwarding table has a row.
  - Every queried device costs three requests more where it has none of the new tables: one each
    for the static VLAN table, the spanning tree port table, and the aggregate port table. It
    stores four observations more, one empty complete list of each new kind.
  - The device gains its VLANs, bridge ports, aggregates, and spanning tree. The stored body of a
    device gains a field for each, by a new tag. A body stored before reads with each empty, so
    an existing database opens unchanged and fills them at the next derivation.
  - The names of the spanning tree's and of aggregation's protocols join the names the
    architecture test forbids in the core.
- **What stays, and the tests that pin it.**
  - The forwarding and resolution entries, their kinds, and their lists: the tests of the
    adapter's forwarding and resolution tables, each unchanged in its assertions.
  - A device without a table costs the eight requests of the forwarding and resolution tables
    and reads no map: the test that counts them stays as it is. A test of its own counts the new
    tables.
  - A map is read only where a table of the bridge has a row: the test of the forwarding tables
    by that name keeps its cases and gains one for an idle bridge.
  - The VLAN of an endpoint's location and of its moves comes from the forwarding entries alone:
    the tests of locations and moves.
  - The links: no rule of the topology reads the new kinds. The tests of links pass unchanged.
  - The recordings of the Zyxel and the four test files that pin them stay. New recordings stand
    beside them.

## Goals served

- G-11: a queried device's VLANs, trunks, aggregates, and spanning tree states are recorded.
- G-16: the API offers them with the device.
- Q-2: the reader only reads.
- Q-4: the core names VLAN, trunk, aggregate, and spanning tree, and no protocol of them.
- Q-5: the cost in requests per device is counted by a test and timed by the load test.
- Q-6: every rule is tested from generated observations and the agents of the simulator, and
  then against recordings of a real device.
- Q-8: each new reading has a fuzz target.

## User stories

1. As an operator, I want to see the VLANs of a switch by number and name, so that I know which
   networks it carries.
2. As an operator, I want to see which VLANs a switch only has configured and which are in force,
   so that I find a VLAN that is defined but carried nowhere.
3. As an operator, I want to see for each port its tagged and untagged VLANs, so that I know which
   networks reach a port.
4. As an operator, I want to see which ports are trunks and their native VLANs, so that I find a
   trunk whose native VLAN differs from its partner's.
5. As an operator, I want to see the VLANs of an idle switch whose forwarding table is empty, so
   that a switch with no traffic still shows its configuration.
6. As an operator, I want to see which ports form an aggregate and toward which partner system,
   so that I know which links are bundled.
7. As an operator, I want to see whether the spanning tree runs on a switch, its version, and
   which bridge is its root, so that I can check that the intended bridge is root.
8. As an operator, I want to see the spanning tree state of each port, so that I know which ports
   the tree blocks.
9. As a security team, I want each of these lists to be complete only where the device's table
   was read to its end, so that a query cut off removes nothing I rely on.
10. As a client of the API, I want these data with the device, so that I need no second request
    per device.
11. As a maintainer, I want the reader to read only standard MIBs, so that each new vendor costs
    no new reading.

## Implementation decisions

- **The decision** is the proposed ADR API-bridge-and-resolution-entries. It supersedes
  API-forwarding-and-resolution-entries, now superseded by API-bridge-and-resolution-entries,
  and carries its clauses 1 to 16 under their numbers, clauses 9 and 10 rewritten. Its clauses
  17 to 36 are new.
- **Before ticket 01, the walk of the real device.** The dispatcher walks the bridge MIBs of the
  maintainer's Zyxel once, by SNMP, with temporary credentials the maintainer hands over in
  the conversation. The maintainer first configures on the device a second VLAN, one tagged
  port, one aggregate of two ports, and the spanning tree, RSTP or STP. The walk stays outside
  the repository and is read for table names alone. No value of it enters a file. The
  dispatcher reports to the maintainer which tables answered. The walk settles:
  - which of the tables the ADR reads the device answers: the static and the current VLAN
    tables with their egress and untagged columns, the port VLAN table, the group `dot1dStp` with
    its port table, the version of RSTP-MIB, IEEE8023-LAG-MIB, and the stack table of IF-MIB;
  - whether the device gives IEEE8021-Q-BRIDGE-MIB instead of Q-BRIDGE-MIB;
  - point 5: how the device shows its aggregate, in IEEE8023-LAG-MIB, in the stack table, as an
    interface of the type of an aggregate, or only in a table of its own.

  Where the walk agrees with the ADR, ticket 01 starts. Where it shows a table the ADR reads
  answering nothing that should answer, or the aggregate in neither of its two sources, the
  dispatcher stops and the maintainer decides. The ADR and the tickets are then revised before
  ticket 01, and an aggregate's source before ticket 03 at the latest.
- **The reader** reads, besides what it reads today:
  - the static VLAN table on every device, and the current VLAN table, the port VLAN table, and
    the bridge port map where a table of the bridge has a row;
  - the aggregate port table of IEEE8023-LAG-MIB on every device, and the stack table of IF-MIB
    only where that table has no row and the device lists an interface of an aggregate's type;
  - the spanning tree port table on every device, and the bridge's spanning tree group and its
    version only where that table has a row.

  Of each table read on every device it reads one column first, and the others only where that
  column has a row. It reads no vendor table, no IEEE table of the 802.1Q bridge or of MSTP, and
  no table per VLAN.
- **The kinds** are `inventory.vlan/1`, `inventory.bridge-port/1`, `inventory.aggregate-port/1`,
  and `inventory.spanning-tree/1`. Each is one observation per entry and a complete list where its
  tables were read to their end. A list read from several tables is incomplete where one of them
  is cut off. The bridge port kind joins the tables indexed by bridge port and the port lists of
  the VLAN tables, so a port is one entry however many tables name it.
- **The inventory** lists with each device the lists in force of the four kinds of its subjects,
  as it lists its interfaces: its VLANs, its bridge ports, its aggregates grouped by the
  aggregate's interface, and its spanning tree. A bridge port with a tagged VLAN is a trunk, by
  one function of the model, and its native VLAN is its PVID. No domain module but the inventory
  reads the new kinds.
- **The store.** The SQLite adapter stores each new field of the device as a field of the
  device's stored body, by a new tag, with no new table and no new schema version (point 6). The
  maintainer approved this one pattern in advance. Clause 9 of
  API-subject-data-ends-after-absence asks a new schema version for a change of the tables, and a
  new field of the body changes none. The resolved addresses of a device were added the same way.
  Should a ticket find that its field needs a new schema version or a table after all, the
  pre-approval does not hold for it. Every ticket that touches the store then runs with the
  maintainer.
- **The API** lists the four fields with the device, in the shape of its other fields.
- **The core's names.** The core says VLAN, bridge port, trunk, native VLAN, aggregate, and
  spanning tree. `stp`, `rstp`, `mstp`, `lacp`, and `pagp` join the names the architecture test
  forbids in a core crate.
- **The simulator.** The agents serve each new table from what a test gives them. The generated
  network gains no bridge table (point 10).
- **The recording.** After ticket 04 the dispatcher records the Zyxel again by SNMPv2c and
  SNMPv3, as on 2026-12-29, with the device configured as for the walk. The anonymizer makes up
  every value that could name the device or its site, so the recordings carry documentation
  values only: VLAN names, the MAC address of a bridge and of a root, and the MAC address of a
  partner system. The maintainer rotates the credentials after it.
- **The overview** names the new tables in the entry of the SNMP adapter and the known limits of
  point 8 beside the per-VLAN forwarding table.
- **The glossary** gains *Aggregate*, *Bridge port*, *Native VLAN*, *Spanning tree*, and *Trunk*.

## Testing decisions

- The reader is tested against the agents of the simulator, as the forwarding and resolution
  tables are: for each kind a list read to its end, an empty one, and one cut off; each value
  mapped by its name; the bit order of a port list; and the requests a device without a table
  costs, counted from what the agent sees. Each test is seen to fail before its rule is written.
- Each reading has a fuzz target through the seam of the adapter's feature `fuzzing`, its seeds
  replayed by the replay test.
- The recorded bytes of each new kind are decoded by the test of the model, as for every kind.
- The inventory is tested through its deriver from generated observations: a device lists the
  lists in force of its subjects, a later complete list replaces them, an incomplete one only
  adds, and a trunk is told by its tagged VLAN.
- The store is tested by a device body stored before the new fields, read back with each empty,
  and by a round trip of each field.
- The API is tested by the device it lists, as the existing tests of the device route do.
- One run end to end, from the agents of the simulator through the collector, the inventory, the
  store, and the API, per ticket: the prior art is the run over a switch that lists the endpoints
  it learned.
- The recordings are tested by derive tests that pin what the Zyxel gives, beside the tests of
  the old recordings, which stay unchanged.
- The load test runs once over the existing generated network after the tickets, with the
  maintainer, and its report is held against Q-5.

## Out of scope

- Every use of the new data in the topology: an aggregate as one link, a trunk port as an uplink,
  an aggregate as one port of the uplink rule, a blocked port marked on its link, and the VLAN of
  a forwarding entry from its port's PVID. A later spec decides them on recorded data (point 1).
- MSTP instances and PVST+: known limits. PVST+ needs a community or a context per VLAN, the
  question of the backlog entry on the per-VLAN forwarding table.
- IEEE8021-Q-BRIDGE-MIB, until a device in view gives it and not Q-BRIDGE-MIB: a known limit.
- The tables of a vendor's MIB, for VLANs, trunks, aggregates, or the spanning tree: a known limit.
- Port roles of the spanning tree: neither BRIDGE-MIB nor RSTP-MIB carries them.
- Bridge tables in the generated network of the load test.
- A change of the specification (point 8).

## ADR impact

- **New:** API-bridge-and-resolution-entries, proposed with this plan. It supersedes
  API-forwarding-and-resolution-entries, now superseded by API-bridge-and-resolution-entries.
  Ticket 01 implements it first, and tickets 02 to 04 implement the rest. Ticket 05 is its
  acceptance, which the maintainer decides after the tests of ticket 01 that first cite it. Its
  citations then move by the identifier alone, since each clause keeps its number.
- **Bind this work, unchanged:** API-subject-data-ends-after-absence (the lists in force, the
  failure list, the end of a subject, and clause 9 on the schema version of the store),
  API-endpoints-joined-by-one-device and API-neighbours-end-at-their-endpoint (the device and its
  fields), API-rest-on-axum-with-tokens, API-snmp-through-proto-snmp,
  ARC-collector-between-core-and-protocols, ARC-ports-and-adapters (clause 10 and the
  architecture test), ARC-protobuf-schemas (a package per kind, recorded bytes),
  ARC-synchronous-core, ARC-topology-derives-after-the-inventory,
  ARC-forwarding-links-only-beyond-doubt and ARC-moves-kept-by-the-topology (which read none of
  the new kinds), OPS-rust-toolchain-gated-by-nuc (the fuzz targets),
  SEC-credentials-sealed-in-sqlite (whose code no ticket touches), and the `NUC-` ADRs that
  `nuc sense binding-adrs` lists, NUC-decisions-are-proposed-then-accepted,
  NUC-decisions-cite-tests, and NUC-large-work-is-planned among them.
- **No specification change.** G-11 stays as written (point 8).
