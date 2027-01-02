# API-routing-neighbours: The SNMP reader sends each OSPF and BGP neighbour of a router as one observation of the reporting device, the inventory lists them with the device, and a run follows their addresses as it follows a management address

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/routing/neighbor/v1/`, its recorded bytes under `schema/recorded/`, the kind `routing.neighbor` of `crates/core-model/src/kinds.rs`, the reading of OSPF-MIB, OSPFV3-MIB, and BGP4-MIB in `crates/adapter-snmp/`, the agents of the simulator in `crates/adapter-snmp/src/simulator.rs`, the fuzz targets of those readings in `crates/fuzz/`, the routing neighbours of `Device` in `crates/core-model/`, their listing in `crates/mod-inventory/`, their store in `crates/adapter-sqlite/`, the contract device of `crates/core-app/`, their output in `crates/adapter-rest/`, the following of their addresses in `crates/mod-discovery/`, their anonymizing in `crates/simulator/`, the names of the architecture test in `crates/app/tests/`

## Context

G-12 asks that the system record a queried router's OSPF and BGP neighbours. The SNMP reader
reads no routing MIB today. No kind, no field of the device, and no test names a routing
neighbour.

The maintainer decided on 2027-01-01, answering the thirteen questions of the plan of G-12:

1. A routing neighbour is a record of its own at the reporting device. It is no link of G-8, and
   no rule of the topology reads it (decision 1).
2. A run follows the address of an OSPF or BGP neighbour within the allowed ranges, as it follows
   a management address. It never follows a router ID. G-2 takes the wording "management or
   routing address", and the maintainer lands that change of the specification (decision 2).
3. A router ID is no identifier of a device. It is data of the entry alone (decision 3).
4. The reader reads the standard MIBs alone: OSPF-MIB, OSPFV3-MIB, and BGP4-MIB (decision 4).
5. Routing instances and VRFs stay out, with a backlog entry (decision 5).
6. The kind is `routing.neighbor/1`. Its state is the MIB's own name of the state (decision 6).
7. The new field of the device goes into its stored body by a new tag, by the pattern the
   maintainer approved in advance for G-11 (decision 7).
8. A lab router of FRRouting, which the maintainer sets up outside the Dev Container, confirms the
   readings, and the Zyxel is queried once for its empty lists (decision 8).
9. `ospf` and `bgp` join the names the architecture test forbids in the core (decision 9).
10. G-12 stays as written. Its limits go into the architecture overview as known limits
    (decision 10).
11. The plan runs no load test (decision 11).

The forces:

- **A link of G-8 joins two ports that face each other.** An OSPF adjacency on a switched LAN
  crosses switches, and three routers on one segment would make a port shared and put the links
  of LLDP in conflict. A BGP session is bound to no port at all. A routing neighbour as a link
  would overstate (Q-3) and break links that are right today. So it is a list of the device, as
  the data of G-11 are.
- **A router ID is unique only within one routing domain.** The same value comes back in another
  domain, in another VRF of the same box, or from a lab router with a default. OSPFv3's router ID
  is an integer, not an address. A merge by it would join the wrong devices (G-5, Q-3).
- **Q-4**: no protocol name in the core. The core reads a routing neighbour's address and nothing
  protocol-specific. The protocol names stand in the payload and in the adapter, as `lldp` does.
- **Q-5**: each table read costs at least one request on each device that lacks it. Three tables
  cost three requests more per device. The last load test took 27 minutes of the 4 hours of Q-5.
- **Q-8**: each new reading is a parser of device data.
- **Q-2**: the reader only reads. Traps of a peer's state change stay out.
- **The pattern of API-bridge-and-resolution-entries**: one observation per entry, a complete list
  where the table was read to its end, a cut incomplete with a failure of its step, one column read
  first and the rest only where it has a row. This ADR copies it. A supersession of that ADR would
  carry its 36 clauses for nothing, so the routing readings are an ADR of their own.
- **G-2**: a router often speaks no LLDP toward another router. Without following a routing
  neighbour, a run stops at the first router. The allowed ranges stay the operator's bound. A
  followed address takes the credentials of its scope by the existing path, so no credential code
  changes.
- **BGP4-MIB** indexes its peer table by an IPv4 address, and its AS numbers stop at 65535. An
  IPv6 peer and a four-octet AS number are beyond it. The BGP4V2 draft expired without an OID, so
  each vendor serves it under a root of its own.

## Decision

We will send each OSPF and BGP neighbour as one observation of its router, listed with it and
followed as a management address.

**The kind.**

1. The kind `routing.neighbor/1` must stand under `schema/scout/routing/neighbor/v1/`. Its payload
   must carry:
   - `protocol`: one of `ospf`, `ospfv3`, and `bgp`;
   - `address`: the neighbour's address, in its textual form;
   - `local_address`: the reporting router's address of a BGP session, empty for OSPF;
   - `interface_index`: the interface index of the local interface, 0 where it is not known;
   - `router_id`: the neighbour's router ID, as four dotted decimal octets;
   - `local_router_id`: the reporting router's own router ID, in the same form;
   - `remote_as` and `local_as`: the neighbour's and the reporting router's AS number, 0 for OSPF;
   - `state`: the state of the neighbour, by clause 11.
2. The subject of each observation must be the subject of the query's other observations: the
   reporting device.
3. The kind must have recorded bytes under `schema/` that a test of `core-model` decodes
   ([ARC-protobuf-schemas §7](ARC-protobuf-schemas.md)).

**The lists.**

4. The reader must send one observation per neighbour.
5. Each protocol must be a list of its own.
   - A table read to its end must be a complete list of its protocol.
   - A table read to its end with no entry must be one complete observation that sets `protocol`
     alone.
   - A table cut off must be marked incomplete, with a `collect.failure/1` that names its step and
     says the target answered
     ([API-subject-data-ends-after-absence §23](API-subject-data-ends-after-absence.md)).
   - A table that answers no row must count as read to its end with no entry.
6. Where a table was cut off in a later column, the reader must send only the rows whose every
   column it read.

**What the reader reads.**

7. The reader must read `ospfNbrState` of `ospfNbrTable` of OSPF-MIB on every device.
   - It must read `ospfNbrRtrId` and the scalar `ospfRouterId` only where that column has a row.
   - It must take `address` from the index `ospfNbrIpAddr`.
   - It must take `router_id` from `ospfNbrRtrId` and `local_router_id` from `ospfRouterId`.
   - Where the index `ospfNbrAddressLessIndex` is not zero, it must take `interface_index` from it.
   - Where that index is zero, it must take `interface_index` from clause 8.
8. The local interface of a numbered OSPF neighbour is the one interface whose address of the same
   query holds the neighbour's address within its prefix.
   - Where no interface or more than one holds it, `interface_index` must be 0.
   - Where the addresses of the same query are not a complete list, `interface_index` must be 0.
   - An address whose prefix length is 0 must hold no neighbour.
9. The reader must read `ospfv3NbrState` of `ospfv3NbrTable` of OSPFV3-MIB on every device.
   - It must read `ospfv3NbrAddress` and the scalar `ospfv3RouterId` only where that column has a
     row.
   - It must take `interface_index` from the index `ospfv3NbrIfIndex`.
   - It must take `router_id` from the index `ospfv3NbrRtrId`.
   - It must take `address` from `ospfv3NbrAddress` and `local_router_id` from `ospfv3RouterId`.
   - It must write an OSPFv3 router ID as the four octets of its value, most significant first.
10. The reader must read `bgpPeerState` of `bgpPeerTable` of BGP4-MIB on every device.
    - It must read `bgpPeerIdentifier`, `bgpPeerLocalAddr`, `bgpPeerRemoteAs`, and the scalars
      `bgpLocalAs` and `bgpIdentifier` only where that column has a row.
    - It must take `address` from the index `bgpPeerRemoteAddr`.
    - It must take `router_id` from `bgpPeerIdentifier`, `local_address` from `bgpPeerLocalAddr`,
      `remote_as` from `bgpPeerRemoteAs`, `local_as` from `bgpLocalAs`, and `local_router_id`
      from `bgpIdentifier`.
    - It must set `interface_index` to 0.
11. The reader must send `state` as the MIB's own name of the value:
    - for OSPF and OSPFv3, `down`, `attempt`, `init`, `twoWay`, `exchangeStart`, `exchange`,
      `loading`, and `full`;
    - for BGP, `idle`, `connect`, `active`, `opensent`, `openconfirm`, and `established`;
    - every other value as `other`.
12. A value out of its form must be sent empty.
    - A router ID or an address of another length than its type must be sent empty.
    - The reader must drop the zone of a zoned address.
13. The reader must not read:
    - a table of a vendor's MIB, nor the BGP4V2 draft under any root;
    - `ospfVirtNbrTable`, `ospfv3VirtNbrTable`, an area, a link state database, or a route;
    - a table per routing instance by a community or a context.
14. A device that gives none of the three tables must cost three requests, one for each column of
    clauses 7, 9, and 10. The reader must read no scalar and no other column of them on such a
    device.

**The simulator and the parsers.**

15. The agents of the simulator must serve each table and scalar of clauses 7 to 10 from what a
    test gives them.
16. `crates/fuzz` must hold a target for each reading of clauses 7, 9, and 10, through the seam of
    the adapter's feature `fuzzing`
    ([OPS-rust-toolchain-gated-by-nuc §10](OPS-rust-toolchain-gated-by-nuc.md)).
17. `simulator record` must make up each router ID, each address, and each AS number of the kind.
    - An address that is an address of a recorded interface must be made up as that address is.
    - An AS number must be made up within 64496 to 64511 of RFC 5398.
    - It must refuse more AS numbers than 64496 to 64511 hold.

**The device.**

18. The inventory must list with each device the lists in force of the kind of its subjects.
    - The lists in force must count per protocol.
    - A complete list of one protocol must replace that protocol's list alone.
19. A router ID must not be an identifier of a device.
    - No rule of the inventory may merge, split, or find a device by it.
20. No rule of the topology may read the kind.
21. The core must name the concepts of the kind as routing neighbour, router ID, autonomous system,
    and state.
    - The names `ospf` and `bgp` must stand in the names the architecture test forbids in a core
      crate ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)).
22. `adapter-sqlite` must store the field that clause 18 adds to the device as a field of the
    device's stored body, by a new tag.
    - A body stored before must read with the field empty.
23. The REST adapter must list the field of clause 18 with the device (G-16).

**The run.**

24. `mod-discovery` must follow the `address` of each routing neighbour as it follows a management
    address of a neighbour report.
    - It must query the address in the same run, once, within the hop limit, where the address
      lies in an allowed range.
    - It must name an address outside the allowed ranges and must not query it.
    - It must not query an address that names no device. It must name the neighbour as not
      queried for having no address, as for a management address.
    - It must not read `router_id`, `local_router_id`, or `local_address`.

**Out of scope:**

- a link of G-8 or a relation between two routers derived from the kind. A later spec decides it.
- IPv6 BGP peers and four-octet AS numbers, which BGP4-MIB cannot carry.
- routing instances and VRFs. The backlog holds their reading.
- a neutral state beside the MIB's name. A later spec may add it within the version.
- routing protocols other than OSPF and BGP.
- the order in which the reader reads its tables, beyond clauses 7 to 10.

## Latitude

- Which columns the reader reads beyond those the clauses name. Each needs no ADR.
- The names of the fuzz targets and of the reader's steps. They need no ADR.
- How the REST adapter shapes the field of clause 18. The API's conventions decide it.

## Alternatives considered

- **A link of G-8 under `topology.neighbor/1`** (question 1 c) — a routing neighbour is not a port
  facing a port. It would make ports shared and put the links of LLDP in conflict.
- **A routing relation the topology derives** (question 1 b) — it needs a device found by router
  ID, which the system cannot do with confidence, and a table of its own. It serves G-15 more than
  G-12.
- **Record only, follow nothing** (question 2 b) — G-2 as written. A run would stop at the first
  router that speaks no LLDP.
- **Follow OSPF alone** (question 2 c) — a BGP peer in the allowed ranges is a device the operator
  asked for. The ranges already keep an outside peer from being asked.
- **A weak identifier `router-id`** (question 3 b) — a new kind of identifier and its rules, and
  nothing that the entry's fields keep from a later spec.
- **A medium identifier** (question 3 c) — it merges two routers of two domains with the same
  router ID.
- **A vendor's BGP4V2 table** (question 4 b and c) — IPv6 peers and four-octet AS numbers. No
  vendor table could be verified, and no router of a vendor is in view.
- **Routing instances by context** (question 5 b) — credential code and the same decision as the
  per-VLAN forwarding table of the backlog.
- **A neutral state** (question 6 b and c) — `up`, `forming`, and `down` mapped by the reader.
  OSPF's `twoWay` is the normal stable state between two routers that are neither DR nor BDR, so a
  mapping misleads.
- **`isis`, `rip`, and `eigrp` forbidden in advance** (question 9 b) — no present need.
- **A supersession of API-bridge-and-resolution-entries** — one record of the reader's lists. It
  would carry 36 clauses that this decision does not change.

## Sources / Prior art

- RFC 4750, *OSPF Version 2 Management Information Base* (OSPF-MIB, obsoletes RFC 1850),
  <https://www.rfc-editor.org/rfc/rfc4750.txt>: root `1.3.6.1.2.1.14`; `ospfRouterId`;
  `ospfNbrTable` indexed by `ospfNbrIpAddr` and `ospfNbrAddressLessIndex`, the latter zero on an
  interface with an address and the ifIndex on an addressless one; `ospfNbrRtrId`; `ospfNbrState`
  with the eight states of clause 11. No column names the local interface of a numbered neighbour.
  RFC 1850 indexes the table the same way.
- RFC 5643, *Management Information Base for OSPFv3* (OSPFV3-MIB),
  <https://www.rfc-editor.org/rfc/rfc5643.txt>: root `1.3.6.1.2.1.191`; `ospfv3RouterId`, an
  Unsigned32; `ospfv3NbrTable` indexed by `ospfv3NbrIfIndex`, `ospfv3NbrIfInstId`, and
  `ospfv3NbrRtrId`; `ospfv3NbrAddress`, the neighbour's IPv6 address on the local link;
  `ospfv3NbrState` with the same eight states. `ospfv3NbrAddressType` expects only IPv6 addresses
  without a zone index. The zone bullet of clause 12 is a rule for what the MIB excludes, as
  API-bridge-and-resolution-entries has one.
- RFC 4273, *Definitions of Managed Objects for BGP-4* (BGP4-MIB),
  <https://www.rfc-editor.org/rfc/rfc4273.txt>: root `1.3.6.1.2.1.15`; `bgpLocalAs`, Integer32
  (0..65535); `bgpIdentifier`; `bgpPeerTable` indexed by `bgpPeerRemoteAddr`, an IpAddress;
  `bgpPeerIdentifier`, `bgpPeerState` with the six states of clause 11, `bgpPeerLocalAddr`, and
  `bgpPeerRemoteAs`, Integer32 (0..65535). `bgpPeerIdentifier` is 0.0.0.0 unless the peer is in
  the state openconfirm or established, so an idle peer's `router_id` is `0.0.0.0`, and the reader
  sends it as read.
- draft-ietf-idr-bgp4-mibv2-15 (BGP4V2-MIB), expired 2014-07-27, root `{ mib-2 XXX }`: an
  address-family independent peer table with a routing instance in its index, never assigned an
  OID. Read through a subagent from the draft's text.
- The documentation and source of FRRouting, read through a subagent: `ospfd` serves OSPF-MIB,
  `ospf6d` OSPFV3-MIB, and `bgpd` BGP4-MIB and the BGP4V2 draft under `1.3.6.1.3.5.1`, each as an
  AgentX subagent of net-snmp. The version that first shipped each MIB was not found.
- RFC 5737, RFC 3849, and RFC 5398, for the documentation ranges of addresses and AS numbers the
  tests and the anonymizer use.
- [API-bridge-and-resolution-entries](API-bridge-and-resolution-entries.md), whose pattern of
  lists, cuts, and first columns this ADR copies.
- The backlog entry on a value out of its range, which fails its step as a timeout.

The column numbers and OIDs were read from the RFC texts on 2027-01-01. The implementing ticket
reads each arc again from the RFC text. The vendor tables of Cisco, Juniper, and Arista were not
verified, since their pages did not load.

## Consequences

- Positive: an operator sees a router's OSPF and BGP neighbours with the device, with each state.
- Positive: a run reaches the routers behind a router that speaks no LLDP, within the allowed
  ranges.
- Positive: the lists in force, the pruning, and silence work unchanged for the kind.
- Negative: every queried device costs three requests more (Q-5). It also stores three
  observations more, one empty complete list per protocol. Decision 11 runs no load test. A test
  counts the requests.
- Negative: a router is queried once per address its neighbours name, not once per router. An
  OSPF neighbour's address is its address on the shared link, so each neighbour of a router
  names another one. Discovery joins two reports only where they share an address. The
  inventory merges the sightings, and each query costs its requests (Q-5).
- Negative: a device that sends a four-octet AS number in `bgpPeerRemoteAs`, out of its range, may
  fail the BGP step as a timeout, as the backlog entry on values out of range describes. Its BGP
  list is then incomplete with a failure that says timeout.
- Negative: an IPv6 BGP peer, a VRF's neighbours, and a virtual OSPF neighbour stay unknown.
- Negative: the local interface of a numbered OSPF neighbour rests on a prefix. An overlap, a /32
  address, or a VRF leaves it 0, never a guess.
- Negative: an eBGP peer inside the allowed ranges is asked with the scope's credentials, as any
  address in the start ranges is (G-1, Q-1).
- Follow-ups: a relation between two routers for G-15; the BGP4V2 table of a vendor; the reading of
  routing instances; a neutral state.

## Enforcement

The tests cite this ADR with `Verifies: API-routing-neighbours`:

- A test of `core-model` decodes the recorded bytes of the kind (clause 3).
- Tests of `crates/adapter-snmp/tests/`, against the agents of the simulator, for each of the
  three tables:
  - a table read to its end is a complete list, one observation per neighbour (clauses 1, 2, 4,
    5);
  - an empty table is one complete observation that sets its protocol alone (clause 5);
  - a table cut off is incomplete, and a failure says the target answered (clause 5);
  - a row cut off in a later column is not sent (clause 6);
  - each state is sent by its name, and an unknown value as `other` (clause 11).
- Tests of the same place decide the fields of each reading (clauses 7 to 10 and 12):
  - an addressless OSPF neighbour takes its interface from the index;
  - a numbered OSPF neighbour takes the one interface whose prefix holds it, and 0 where none,
    two, or an incomplete address list does (clause 8);
  - an OSPFv3 router ID is written as four octets;
  - a BGP peer sets its AS numbers and its local address.
- A test counts the requests of a device without any of the three tables (clause 14).
- A test of `crates/simulator/tests/` finds no router ID, address, or AS number given in a
  recording (clause 17).
- A test of `mod-inventory`, from generated observations, lists each protocol's neighbours in
  force with the device. A complete list of one protocol leaves the others (clause 18).
- A test of `mod-inventory` finds two devices with the same router ID kept apart (clause 19).
- A test of `mod-topology` derives no link between two devices that report each other as routing
  neighbours (clause 20).
- The architecture test fails on each name of clause 21 in a core crate.
- A test of `adapter-sqlite` reads a device body stored without the field and finds it empty
  (clause 22).
- A test of `crates/app/tests/run.rs` lists the routing neighbours with the device through the
  REST API (clause 23).
- Tests of `crates/mod-discovery/tests/` query a routing neighbour's address in the allowed ranges,
  once, within the hop limit, and name one outside. A router ID in the ranges is not queried
  (clause 24).
- The replay test `crates/adapter-snmp/tests/fuzz_replay.rs` replays the seeds of each target and
  cites this ADR and Q-8 (clause 16).

**Not mechanically decidable:** that the reader reads no vendor table, no BGP4V2 table, no virtual
neighbour table, and no table per routing instance (clause 13). No test sees a request the agents
do not answer. Review reads the reader.
