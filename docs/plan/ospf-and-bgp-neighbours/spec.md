# Spec: A queried router's OSPF and BGP neighbours are recorded with it

<!-- Planned on 2027-01-01 for G-12. The maintainer answered the thirteen questions of the plan the
     same day: a record of its own at the device, no link of G-8 (decision 1); a run follows the
     address of an OSPF or BGP neighbour within the allowed ranges, never a router ID, and G-2
     takes the wording "management or routing address", a change the maintainer lands (decision
     2); a router ID is no identifier (decision 3); the standard MIBs alone (decision 4); VRFs out,
     with a backlog entry (decision 5); the kind routing.neighbor/1, its state by the MIB's name
     (decision 6); the advance approval for the store as with G-11 (decision 7); an FRR lab router
     the maintainer sets up outside the container, plus the Zyxel once, in ticket 08 (decision 8);
     ospf and bgp forbidden in the core (decision 9); G-12 stays as written, its limits named in
     the overview (decision 10); no load test (decision 11); ticket 01 starts only after tickets
     03 and 05 of proto-snmp-on-the-async-snmp-release have merged (decision 12); FDP and EDP out,
     with a backlog entry (decision 13). Every value here is a documentation value. -->

## Problem

An operator looks at a router in Scout and sees its interfaces, its addresses, the addresses it
resolves, and the neighbours it reports by LLDP or CDP. The operator cannot see with whom the
router exchanges routes:

- which OSPF neighbours it has, on which interface, and whether each adjacency is full;
- which BGP peers it has, in which autonomous system, and whether each session is established.

G-12 asks for exactly this. Routers often speak no LLDP toward each other. A run that starts at
one router therefore stops there: it learns of no router behind it, even where that router's
address lies in the allowed ranges.

## Solution

When Scout queries a router, it records the router's OSPF, OSPFv3, and BGP neighbours. The
operator finds them with the device, in the inventory and through the API:

- each neighbour with its protocol, its address, its router ID, and its state by the protocol's
  own name, such as `full` or `established`;
- for OSPF, the local interface of the neighbour, where the router's tables tell it;
- for BGP, the local address of the session and both autonomous systems.

Each protocol is a complete list where the router's table was read to its end, as every list of
Scout is. A table cut off adds and removes nothing (G-17). A run queries each neighbour's address
that lies in the allowed ranges, once, within the hop limit, as it queries a neighbour's
management address today (G-2, once its wording names routing addresses). It names each address
outside the ranges and does not query it. It never queries a router ID.

## Existing behaviour

- **What changes.**
  - Every queried device costs three requests more where it runs neither protocol: one each for
    the OSPF, the OSPFv3, and the BGP neighbour table. It stores three observations more, one
    empty complete list per protocol.
  - The device gains its routing neighbours. Its stored body gains a field by a new tag. A body
    stored before reads with the field empty, so an existing database opens unchanged and fills
    the field at the next derivation.
  - A run follows the address of a routing neighbour as it follows a management address.
  - `ospf` and `bgp` join the names the architecture test forbids in the core.
- **What stays, and the tests that pin it.**
  - Every existing reading and its cost: the tests of the adapter that count the requests of a
    device without a table, for the forwarding and resolution tables and for the tables of G-11,
    unchanged in their assertions. A test of its own counts the new tables.
  - The links of G-8 and G-9: no rule of the topology reads the new kind. The tests of links pass
    unchanged.
  - The identity of a device (G-5): the router ID is no identifier. The tests of identity pass
    unchanged.
  - The following of a management address and every reason a neighbour is not followed: the tests
    of the targets of a run in discovery, unchanged in their assertions.
  - The recordings of the Zyxel and the tests that pin them. A new recording stands beside them.

## Goals served

- G-12: a queried router's OSPF and BGP neighbours are recorded.
- G-2: a run queries a routing neighbour in the allowed ranges, once the maintainer has landed the
  wording "management or routing address" (decision 2).
- G-16: the API offers the routing neighbours with the device.
- G-17 and Q-3: each list is complete only where its table was read to its end.
- Q-2: the reader only reads.
- Q-4: the core names routing neighbour, router ID, autonomous system, and state, and no protocol.
- Q-5: the cost in requests per device is counted by a test (decision 11).
- Q-6: every rule is tested from generated observations and the agents of the simulator, and then
  against a recording of a lab router.
- Q-8: each new reading has a fuzz target.

## User stories

1. As an operator, I want to see a router's OSPF neighbours with their router IDs, so that I know
   which routers it forms adjacencies with.
2. As an operator, I want to see the state of each OSPF adjacency, so that I find an adjacency
   stuck below `full` or `twoWay`.
3. As an operator, I want to see the local interface of each OSPF neighbour, so that I know on
   which link the adjacency runs.
4. As an operator, I want to see a router's OSPFv3 neighbours, so that the IPv6 side of the
   routing is not missing.
5. As an operator, I want to see a router's BGP peers with their autonomous systems and states, so
   that I find a session that is not established.
6. As an operator, I want a run to query the routers behind a router that speaks no LLDP, where
   their addresses lie in the allowed ranges, so that one run maps the routed part of the network.
7. As an operator, I want a peer outside the allowed ranges named and not queried, so that a run
   never asks a provider's router.
8. As a security team, I want each list to be complete only where the router's table was read to
   its end, so that a query cut off removes no neighbour I rely on.
9. As a security team, I want two routers that share a router ID kept apart, so that a lab default
   never merges two devices.
10. As a client of the API, I want the routing neighbours with the device, so that I need no second
    request per device.
11. As a maintainer, I want the reader to read only the standard MIBs, so that each new vendor
    costs no new reading.

## Implementation decisions

- **The decision** is the proposed ADR API-routing-neighbours. Its clauses 1 to 24 are new. It
  supersedes nothing. It copies the pattern of lists of API-bridge-and-resolution-entries.
- **The order against the open plan.** Ticket 01 starts only after tickets 03 and 05 of
  `proto-snmp-on-the-async-snmp-release` have merged (decision 12). Both touch the SNMP adapter,
  and G-12 then builds on an accepted ADR of the library.
- **The reader** reads, besides what it reads today:
  - the state column of the OSPF neighbour table of OSPF-MIB on every device, and the neighbour's
    router ID and the router's own only where it has a row;
  - the state column of the OSPFv3 neighbour table of OSPFV3-MIB on every device, and the
    neighbour's address and the router's own router ID only where it has a row;
  - the state column of the BGP peer table of BGP4-MIB on every device, and the peer's
    identifier, the local address, the remote AS, the local AS, and the router's identifier only
    where it has a row.

  It reads no vendor table, no BGP4V2 table, no virtual neighbour, no area, and no route
  (decision 4).
- **The local interface.** An OSPFv2 neighbour on an addressless interface takes the interface
  from the table's index. A numbered one takes the one interface of the same query whose address
  prefix holds the neighbour's address, else none. An OSPFv3 neighbour takes it from the index.
  A BGP peer has none, since a session is bound to no port.
- **The kind** is `routing.neighbor/1`, one observation per neighbour, one list per protocol
  (decision 6). Its state is the MIB's own name of the value. The router ID is data of the entry,
  never an identifier (decision 3).
- **The inventory** lists with each device the routing neighbours in force of its subjects, per
  protocol, as it lists its interfaces. No rule of the topology reads the kind (decision 1).
- **The store.** The SQLite adapter stores the new field of the device as a field of the device's
  stored body, by the next free tag, with no new table and no new schema version. The maintainer
  approved this one pattern in advance, as for G-11 (decision 7). Should the field need a new
  schema version or a table after all, the approval does not hold, and the ticket runs with the
  maintainer.
- **The API** lists the routing neighbours with the device, in the shape of its other lists.
- **The run.** Discovery reads the new kind beside the neighbour reports. It follows each
  routing neighbour's address by the rules of a management address: in the allowed ranges, once,
  within the hop limit, and never where an address of the same device is excluded. An address that
  names no device, such as a link-local one, is dropped. It reads no router ID (decision 2).
- **The specification.** The maintainer lands the wording of G-2, "a neighbour whose management or
  routing address lies in an allowed range" (decision 2). Ticket 09 carries the draft. Ticket 05
  follows the addresses only after it has landed, since the specification wins over an ADR.
- **The core's names.** The core says routing neighbour, router ID, autonomous system, and state.
  `ospf` and `bgp` join the names the architecture test forbids in a core crate (decision 9).
- **The simulator.** The agents serve each new table and scalar from what a test gives them. The
  anonymizer of the recording makes up router IDs, neighbour and local addresses, and AS
  numbers, the last within the documentation ranges of RFC 5398.
- **The lab router.** After the anonymizer, the dispatcher records a lab router of FRRouting that
  the maintainer sets up outside the Dev Container, with OSPF, OSPFv3, and BGP toward a second
  instance. It queries the Zyxel once too, for its three empty lists (decision 8). The maintainer
  hands over temporary credentials in the conversation and rotates them after.
- **The overview** names the new tables in the entry of the SNMP adapter, the field in the entry
  of the inventory, and the routing neighbour in the entry of discovery. It names as known limits
  IPv6 BGP peers, four-octet AS numbers, routing instances and VRFs, virtual OSPF neighbours, and
  the local interface by prefix (decision 10).
- **The glossary** gains *Routing neighbour* and *Router ID*.

## Testing decisions

- The reader is tested against the agents of the simulator, as the bridge tables are: for each
  protocol a list read to its end, an empty one, one cut off, and a row cut off in a later column;
  each state by its name; each field; and the requests a device without a table costs, counted
  from what the agent sees. Each test is seen to fail before its rule is written.
- Each reading has a fuzz target through the seam of the adapter's feature `fuzzing`, its seeds
  replayed by the replay test.
- The recorded bytes of the kind are decoded by the test of the model, as for every kind.
- The inventory is tested through its deriver from generated observations: a device lists the
  lists in force per protocol, a complete list of one protocol leaves the others, and two devices
  with one router ID stay apart.
- The store is tested by a device body stored before the new field, read back with it empty, and
  by a round trip of the field.
- The run is tested in discovery from generated observations, beside the tests of a
  management address, and once end to end over the agents of the simulator.
- The API is tested by the device it lists, in a run end to end: the prior art is the run over an
  idle switch that lists its VLANs.
- The anonymizer is tested by its recording tests: a value given does not stand in the recording.
- The lab router's recording is tested by derive tests that pin what it gives.
- No load test runs (decision 11). The count of requests of a device without the tables decides
  the cost.

## Out of scope

- A link of G-8 made of a routing neighbour, and any rule of the topology that reads the kind
  (decision 1).
- A routing relation between two routers that the topology derives, resolved by router ID
  (decisions 1 and 3). The spec of G-15 may ask for it.
- IPv6 BGP peers and four-octet AS numbers, the BGP4V2 draft, and every vendor table (decision 4).
- Routing instances and VRFs read per context or community (decision 5). The backlog holds them.
- OSPF virtual neighbours, areas, link state databases, routes, and route tables. IS-IS, RIP,
  EIGRP, and every other routing protocol.
- A neutral state beside the MIB's name (decision 6).
- Traps of a peer's state change: the system only reads (Q-2).
- FDP and EDP of G-8 (decision 13). The backlog holds them.
- A load test (decision 11).
- A change of the specification beyond the wording of G-2 (decisions 2 and 10).

## ADR impact

- **New:** API-routing-neighbours, proposed with this plan. Ticket 01 implements it first. Tickets
  02 to 06 and 10 to 12 implement the rest. Ticket 07 is its acceptance, which the maintainer
  decides after the tests that cite it and the lab router of ticket 08.
- **Bind this work, unchanged:** API-bridge-and-resolution-entries (the pattern of lists it
  copies, and the addresses of a query), API-subject-data-ends-after-absence (the lists in force,
  the failure list, the end of a subject, and clause 9 on the schema version of the store),
  API-neighbours-end-at-their-endpoint (what names no device, in discovery, and the rating
  of identifiers a router ID does not join), API-endpoints-joined-by-one-device (the device's
  fields), API-proto-snmp-on-the-release (the library the reader reads through, once accepted by
  ticket 05 of its plan), API-rest-on-axum-with-tokens, ARC-collector-between-core-and-protocols,
  ARC-ports-and-adapters (clause 10 and the architecture test), ARC-protobuf-schemas (a package
  per kind, recorded bytes), ARC-synchronous-core, ARC-topology-derives-after-the-inventory,
  OPS-rust-toolchain-gated-by-nuc (the fuzz targets), SEC-secret-scan-as-declared-check (the
  recording), DEV-agent-harness-of-three (the cap and the credentials no ticket touches), and the
  `NUC-` ADRs that `nuc sense binding-adrs` lists, NUC-decisions-are-proposed-then-accepted,
  NUC-decisions-cite-tests, NUC-documents-are-fixed, and NUC-large-work-is-planned among them.
- **The specification changes in G-2 alone** (decision 2), by the maintainer, in ticket 09. G-12
  stays as written (decision 10).
