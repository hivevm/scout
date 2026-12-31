# API-bridge-and-resolution-entries: The SNMP reader sends each entry of a bridge's tables and of a resolution table as one observation of the reporting device, and reads a bridge's maps where a table of the bridge has a row

- **Status:** 🟡 proposed
- **Date:** 2026-12-30
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/topology/forwarding/v1/`, `schema/scout/net/resolution/v1/`, the packages of `inventory.vlan`, `inventory.bridge-port`, `inventory.aggregate-port`, and `inventory.spanning-tree` under `schema/scout/inventory/`, the kinds of `crates/core-model/src/kinds.rs`, the reading of BRIDGE-MIB, Q-BRIDGE-MIB, RSTP-MIB, IEEE8023-LAG-MIB, the stack table of IF-MIB, and IP-MIB in `crates/adapter-snmp/`, the agents of the simulator in `crates/adapter-snmp/src/simulator.rs`, the fuzz targets of those readings in `crates/fuzz/`, the bridge fields of `Device` and the trunk of `crates/core-model/`, their listing in `crates/mod-inventory/`, their store in `crates/adapter-sqlite/`, their output in `crates/adapter-rest/`, the names of the architecture test in `crates/app/tests/`
- **Supersedes:** [API-forwarding-and-resolution-entries](API-forwarding-and-resolution-entries.md)

## Context

G-11 asks that the system record a queried device's VLANs, trunks, aggregates, and STP states.
The SNMP reader reads none of them today. It reads of a bridge only its forwarding table, the map
of its bridge ports to interfaces, and the one column of the current VLAN table that maps a
filtering database to a VLAN.

The maintainer decided on 2026-12-30, answering the ten questions of the plan of G-11, each by its
recommendation:

1. The plan records G-11's four subjects and serves them with the device. The topology uses none
   of them. A later spec decides their use in the links (point 1).
2. A trunk is a port with at least one tagged VLAN. Its native VLAN is its PVID. The glossary gains
   the terms (point 2).
3. One new ADR supersedes the reading clauses 8 to 13 of
   API-forwarding-and-resolution-entries and takes the readings of G-11. The bridge port map and
   the VLAN tables are read where a table of the bridge has a row (point 3).
4. The new kinds are `inventory.vlan`, `inventory.bridge-port`, `inventory.aggregate-port`, and
   `inventory.spanning-tree` (point 4).
5. Aggregates come from IEEE8023-LAG-MIB, else from `ifStackTable` (point 5).
6. Each new field of the device is stored as a new field of its stored body, by a new tag, with
   no new schema version and no new table (point 6).
7. The core says "spanning tree". The names `stp`, `rstp`, `mstp`, `lacp`, and `pagp` join the
   names the architecture test forbids in the core (point 7).
8. MSTP instances, PVST+, vendor MIBs, IEEE8021-Q-BRIDGE-MIB, and port roles are known limits.
   G-11 stays as written (point 8).

The forces:

- **Clauses 9 and 10 of API-forwarding-and-resolution-entries** read the bridge port map and
  `dot1qVlanCurrentTable` only where the forwarding table has a row. Every table of G-11 but the
  aggregates lists bridge ports or is indexed by them, so it needs the map. A bridge whose
  forwarding table is empty, such as an idle switch, would give no data of G-11 under those
  clauses.
- **One ADR, not two.** A supersession replaces a whole ADR
  ([NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md)). The record has no
  supersession of one clause. A successor of the reading clauses alone must so carry the kinds of
  clauses 1 to 7 too. The old ADR kept its kinds and its readings together by the maintainer's
  choice of 2026-12-27 (its point 15). The kinds of G-11 follow the pattern of its clauses 5 to 7.
  A second ADR for the new kinds would split one pattern over two records, and a reader of the
  readings would need both. So this ADR carries the old one and adds the kinds and readings of
  G-11.
- **Q-4**: no protocol name in the core. An observation kind may name the domain concept
  ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)). VLAN, trunk, aggregate, and spanning
  tree are concepts. Q-BRIDGE-MIB, LACP, and RSTP are their sources.
- **Q-5**: each table read costs at least one request on each device that lacks it. A full run
  over 50,000 simulated devices must stay within 4 hours.
- **Q-8**: each new reading is a parser of device data.
- **Q-2**: the reader only reads.
- **The SQLite adapter**: a field added to the device does not compile in its stored body until
  it is stored. The body is a prost message, so a body stored before a new tag reads with that
  field empty. The adapter added the resolved addresses of a device that way, without a new
  schema version. Clause 9 of
  [API-subject-data-ends-after-absence](API-subject-data-ends-after-absence.md) asks a new schema
  version only of a change of the tables. A new field of a body changes no table.

**What this ADR carries.**

- Clauses 1 to 8 and 11 to 16 are the clauses 1 to 8 and 11 to 16 of
  [API-forwarding-and-resolution-entries](API-forwarding-and-resolution-entries.md), word for
  word, under the same numbers. Clause 6 cites the successor of the ADR the old clause cited.
- Clauses 9 and 10 are rewritten. The map and the current VLAN table are read where a table of
  the bridge has a row, not only where the forwarding table has one.
- Clauses 17 to 36 are new.

Where each old clause went, for the move of its citations at the acceptance:
API-forwarding-and-resolution-entries §n becomes API-bridge-and-resolution-entries §n.

The walk of the real device before the first ticket checks the assumptions this ADR rests on, by
table names alone. A device may give only IEEE8021-Q-BRIDGE-MIB, or may show an aggregate in none
of the two sources of clauses 25 and 26. Where the walk shows one of these, this ADR is revised
before the first ticket.

## Decision

We will send each entry of a bridge's tables and of a resolution table as one observation of its
device.

**The kinds.**

1. The kind `topology.forwarding/1` must stand under `schema/scout/topology/forwarding/v1/`. Its
   payload must carry:
   - `mac`: the MAC address of the entry, six lowercase hexadecimal pairs separated by colons;
   - `interface_index`: the interface index of the port, 0 where the device maps the port to none;
   - `bridge_port`: the bridge port the device's table names, 0 for none;
   - `vlan`: the VLAN of the entry, 0 where it is not known;
   - `status`: one of `learned`, `self`, `static`, `invalid`, and `other`.
2. The kind `net.resolution/1` must stand under `schema/scout/net/resolution/v1/`. Its payload
   must carry:
   - `address`: the IP address of the entry, in its textual form;
   - `mac`: the MAC address it resolves to, in the form of clause 1;
   - `interface_index`: the interface index of the entry;
   - `type`: one of `dynamic`, `static`, `local`, `invalid`, and `other`.
3. The subject of each observation of both kinds must be the subject of the query's other
   observations: the reporting device.
4. Each kind must have recorded bytes under `schema/` that a test of `core-model` decodes
   ([ARC-protobuf-schemas §7](ARC-protobuf-schemas.md)).

**The lists.**

5. The reader must send one observation per entry.
6. A table read to its end must be a complete list of its kind.
   - A table read to its end with no entry must be one complete observation whose payload sets
     nothing.
   - A table cut off must be marked incomplete, with a `collect.failure/1` that names its step and
     says the target answered
     ([API-subject-data-ends-after-absence §23](API-subject-data-ends-after-absence.md)).
7. A table that answers no row must count as read to its end with no entry, as a neighbour table
   does.
   - A device that gives no forwarding table thus sends the empty complete list of clause 6.

**The forwarding table.**

8. The reader must read the forwarding table from `dot1qTpFdbTable` of Q-BRIDGE-MIB.
   - Where that table has no row, the reader must read `dot1dTpFdbTable` of BRIDGE-MIB.
   - The reader must not read a table of a vendor's MIB, nor a table per VLAN by a community or a
     context.
9. The reader must map each bridge port to its interface index by `dot1dBasePortIfIndex`.
   - The tables of the bridge are `dot1qTpFdbTable`, `dot1dTpFdbTable`, `dot1qVlanStaticTable`,
     and `dot1dStpPortTable`.
   - The reader must read the map only where a table of the bridge has a row.
   - A bridge port the device maps to no interface must keep its number and set
     `interface_index` to 0.
10. The reader must set `vlan` from `dot1qVlanFdbId`, where exactly one VLAN maps to the entry's
    filtering database. Otherwise it must set 0.
    - The reader must read `dot1qVlanCurrentTable` only where a table of the bridge has a row.
    - The table is indexed by a time mark and a VLAN. The reader must count a VLAN once, however
      many time marks the walk gives it under.
11. The reader must map each status of the MIB to its value of clause 1:
    - learned(3) to `learned`, self(4) to `self`, mgmt(5) to `static`, and invalid(2) to `invalid`;
    - every other value to `other`.

    The reader must send every entry, whatever its status.

**The resolution table.**

12. The reader must read the resolution table from `ipNetToPhysicalTable` of IP-MIB, for IPv4 and
    IPv6.
    - Where that table has no IPv4 row, the reader must also read `ipNetToMediaTable`, for IPv4.
    - This holds where the table has no row at all too.
13. The reader must map each type of the MIB to its value of clause 2:
    - dynamic, static, local, and invalid to their names;
    - every other value to `other`.

    The reader must send every entry, whatever its type.
14. An entry whose MAC address has not six bytes must be sent with `mac` empty.
    - An entry whose address is neither an IPv4 nor an IPv6 address must be sent with `address`
      empty.
    - The reader must drop the zone of a zoned address.
    - A forwarding entry whose index gives no MAC address of six bytes must be sent with `mac`
      empty.

**The simulator and the parsers.**

15. The agents of the simulator must serve the four tables and the two maps of clauses 8 to 12 from
    what a test gives them.
16. `crates/fuzz` must hold a target for each reading of clauses 8 to 12, its maps included,
    through the seam of the adapter's feature `fuzzing`
    ([OPS-rust-toolchain-gated-by-nuc §10](OPS-rust-toolchain-gated-by-nuc.md)).

**The kinds of the bridge.**

17. The kind `inventory.vlan/1` must stand under `schema/scout/inventory/`, one package of its
    own. Its payload must carry:
    - `vlan`: the VLAN's number;
    - `name`: its name, empty where the device gives none;
    - `status`: one of `permanent`, `dynamic`, `inactive`, and `other`.
18. The kind `inventory.bridge-port/1` must stand under `schema/scout/inventory/`, one package of
    its own. Its payload must carry:
    - `bridge_port`: the bridge port's number;
    - `interface_index`: its interface index, 0 where the device maps the port to none;
    - `tagged`: the VLANs of which the port is a tagged member, in ascending order;
    - `untagged`: the VLANs of which the port is an untagged member, in ascending order;
    - `native_vlan`: the port's PVID, 0 where it is not known;
    - `state`: its spanning tree state, one of `disabled`, `blocking`, `listening`, `learning`,
      `forwarding`, `broken`, and `other`, empty where it is not known.
19. The kind `inventory.aggregate-port/1` must stand under `schema/scout/inventory/`, one package
    of its own. Its payload must carry:
    - `interface_index`: the interface index of the port;
    - `aggregate_index`: the interface index of the aggregate the port is attached to, 0 for
      none;
    - `partner_system`: the MAC address of the partner's system, in the form of clause 1, empty
      where it is not known.
20. The kind `inventory.spanning-tree/1` must stand under `schema/scout/inventory/`, one package
    of its own. Its payload must carry:
    - `version`: one of `compatible`, `rapid`, and `other`, empty where it is not known;
    - `priority`: the bridge's priority;
    - `root_priority` and `root_mac`: the priority and the MAC address of the designated root;
    - `root_cost`: the cost of the path to the root;
    - `root_port`: the bridge port toward the root, 0 for none;
    - `root_interface_index`: the interface index of that port, 0 where it is not known.
21. Clauses 3 to 7 must hold for each kind of clauses 17 to 20.
    - A VLAN is one entry, however many of the VLAN tables list it.
    - A bridge port is one entry, however many of the tables of clauses 9, 23, 24, and 27 name
      it.
    - The spanning tree of a bridge is one entry.
    - A list read from several tables must be complete only where each of those tables was read
      to its end. One table cut off makes the list incomplete.
    - Where a table of a list was cut off, the reader must send only the entries whose row of
      that table it read.
    - For each list a cut leaves incomplete, the reader must send a `collect.failure/1` of that
      list's step. It must send it also where it reads the table cut off for another step.
    - Where a VLAN table was cut off, the reader must send no bridge port.
    - A table that clauses 9, 10, 24, 26, or 28 leave unread counts as read to its end with no
      entry.

**What the reader reads of a bridge.**

22. The reader must read `dot1qVlanStaticTable` of Q-BRIDGE-MIB on every device.
    - It must read `dot1qVlanStaticName` first. It must read the table's other columns only
      where that column has a row.
    - The VLANs of a device must be those of `dot1qVlanCurrentTable` and of
      `dot1qVlanStaticTable`.
    - It must read the port lists of `dot1qVlanCurrentTable` only where its column
      `dot1qVlanFdbId` or `dot1qVlanStatus` has a row.
    - The reader must take a VLAN's `name` from `dot1qVlanStaticName`.
    - The reader must map `dot1qVlanStatus` to `status`: other(1) to `other`, permanent(2) to
      `permanent`, dynamicGvrp(3) to `dynamic`, and every other value to `other`.
    - A VLAN that the static table lists and the current table does not must have the status
      `inactive`.
23. The reader must take a VLAN's member ports from `dot1qVlanCurrentEgressPorts` and
    `dot1qVlanCurrentUntaggedPorts`.
    - Where the current table gives no egress list for the VLAN, the reader must take them from
      `dot1qVlanStaticEgressPorts` and `dot1qVlanStaticUntaggedPorts`.
    - A port in the egress list and not in the untagged list is a tagged member of the VLAN.
    - Where the current table gives an egress list and no untagged list for the VLAN, each member
      is a tagged member. The reader must not take the static untagged list for that VLAN.
    - A port in both lists is an untagged member.
    - The reader must read a list by the bit order of the MIB: the most significant bit of the
      first octet is bridge port 1.
24. The reader must take a bridge port's `native_vlan` from `dot1qPvid` of `dot1qPortVlanTable`.
    - The reader must read that table only where a table of the bridge has a row.
25. The reader must read `dot3adAggPortTable` of IEEE8023-LAG-MIB on every device.
    - It must read `dot3adAggPortAttachedAggID` first. It must read
      `dot3adAggPortPartnerOperSystemID` only where that column has a row.
    - The reader must send every row, whatever its aggregate.
    - A partner system whose address has not six bytes, or whose bytes are all zero, must be sent
      with `partner_system` empty.
26. Where `dot3adAggPortTable` has no row, the reader must read `ifStackTable` of IF-MIB, but only
    where the device's interfaces include one of IANA type 161, `ieee8023adLag`.
    - A row of that table whose higher interface is of that type is an aggregate port.
    - Its lower interface is the port, and its higher interface is the aggregate.
    - A row whose lower interface is 0 names no port.
    - Such a port must be sent with `partner_system` empty.
27. The reader must read `dot1dStpPortState` of `dot1dStpPortTable` of BRIDGE-MIB on every
    device.
    - It must map disabled(1), blocking(2), listening(3), learning(4), forwarding(5), and
      broken(6) to their names, and every other value to `other`.
28. Where `dot1dStpPortTable` has a row, the reader must read the spanning tree of the bridge
    from the group `dot1dStp` of BRIDGE-MIB, and its version from `dot1dStpVersion` of RSTP-MIB.
    - The reader must map stpCompatible(0) to `compatible`, rstp(2) to `rapid`, and every other
      value to `other`. Where the device gives no version, `version` must be empty.
    - A designated root of other than eight octets must be sent with `root_priority` 0 and
      `root_mac` empty.
    - The reader must map `root_port` to its interface by the map of clause 9.
    - Where `dot1dStpPortTable` has no row, the reader must send the spanning tree as the empty
      complete list of clause 6.
29. The reader must not read, for any kind of clauses 17 to 20:
    - a table of a vendor's MIB;
    - a table of IEEE8021-Q-BRIDGE-MIB or of IEEE8021-MSTP-MIB;
    - a table per VLAN by a community or a context.
30. The agents of the simulator must serve each table of clauses 22 to 28 from what a test gives
    them.
31. `crates/fuzz` must hold a target for each reading of clauses 22 to 28, through the seam of the
    adapter's feature `fuzzing`.

**The device.**

32. The inventory must list with each device the lists in force of clauses 17 to 20 of its
    subjects, as it lists its interfaces.
    - The device must list its VLANs, its bridge ports, and its spanning tree.
    - It must list each aggregate by the aggregate's interface index. Each aggregate must list its
      member ports and the partner systems they name.
    - A port whose `aggregate_index` is 0 must belong to no aggregate.
33. A bridge port must count as a trunk where it is a tagged member of at least one VLAN. Its
    native VLAN is its `native_vlan`.
34. The core must name the concepts of clauses 17 to 20 as VLAN, bridge port, trunk, native VLAN,
    aggregate, and spanning tree.
    - The names `stp`, `rstp`, `mstp`, `lacp`, and `pagp` must stand in the names the
      architecture test forbids in a core crate
      ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)).
35. `adapter-sqlite` must store each field that clause 32 adds to the device as a field of the
    device's stored body, by a new tag.
    - A body stored before must read with each such field empty.
36. The REST adapter must list each field of clause 32 with the device (G-16).

**Out of scope:**

- what the topology derives from the data of G-11, such as an aggregate as one link. A later
  spec decides it.
- the per-VLAN reading of one vendor's BRIDGE-MIB, and PVST+. The backlog holds the first.
- MSTP instances, port roles, IEEE8021-Q-BRIDGE-MIB, and the tables of a vendor's MIB.
- the VLAN of a forwarding entry from its port's PVID.
- the forwarding tables of a vendor's MIB, and the tables of a firewall's sessions.
- the order in which the reader reads its tables, beyond clauses 8, 12, 22, 25, 26, and 28.

## Latitude

- Which columns the reader reads beyond those the clauses name. Each needs no ADR.
- The names of the fuzz targets and of the packages under `schema/scout/inventory/`. They need no
  ADR.
- How the REST adapter shapes the fields of clause 32. The API's conventions decide it.

## Alternatives considered

- **Keep clauses 9 and 10** (question 3 c) — no request more for the map. A bridge with an empty
  forwarding table would record no VLAN, no trunk, and no spanning tree, which is the idle switch
  an operator wants to see.
- **The kinds in one ADR and the readings in another** (question 3 b) — the successor of the old
  reading clauses must carry its kinds anyway, since a supersession is whole. The new kinds
  follow its pattern of lists. Two records would split it.
- **Fields of `inventory.interface/1` for each port's data** (question 4 b) — no change of the
  SQLite adapter, since the interface proto is stored as it is. The interface list would then be
  complete only where every bridge table is, so one table cut off would mark the interfaces
  incomplete.
- **Names under `topology.`** (question 4 c) — the inventory derives them onto the device, and the
  topology uses none of them yet.
- **The bridge port map read on every device** — one request more on each device without a
  bridge. The tables of the bridge of clause 9 already tell a bridge apart.
- **IEEE8023-LAG-MIB alone** (question 5 b) — a device that shows an aggregate only in its stack
  table would show none. **`ifStackTable` alone** (question 5 c) — no partner system.
- **A trunk as a port in more than one VLAN** (question 2 b) — an access port in a voice VLAN
  would count. The 802.1Q sense, a tagged member, is decidable from the standard tables.
- **The protocol names in the core** (question 7 b) — the core names no neighbour protocol, and
  Q-4 reads the same for the spanning tree and aggregation.
- **A new schema version with tables of their own** (question 6 c) — tables a filter does not
  need yet, and a step of the schema for each.

**Carried from API-forwarding-and-resolution-entries**, whose questions and points they name:

- **One observation per table** (question 5 b) — fewer envelopes. A table cut off would then be
  one incomplete observation that replaces nothing and adds nothing new per entry, and the
  repository would compare thousands of entries as one payload. The lists in force would need a
  rule of their own.
- **The bridge port alone, mapped in the core** — the core would read a term of a MIB. The reader
  holds the map.
- **The filtering database alone, mapped in the core** (question 12 b) — the same reason. The core
  reads a VLAN.
- **Only learned entries** — smaller lists. A self entry recognizes the switch, and the status is
  evidence. The rules may read more statuses later without a new version.
- **`ipNetToMediaTable` first** — it is deprecated and holds IPv4 alone. Point 6 decided the order.
- **`ipNetToMediaTable` only where the physical table has no row** — the draft's fallback. An agent
  that gives IPv6 in the physical table and IPv4 in the media table alone would lose every IPv4
  entry. Point 10 reads the media table there too. It costs two requests on such a device.
- **Two kinds per family, one for ARP and one for Neighbor Discovery** — a protocol name in the
  core, and the same rule twice.

## Sources / Prior art

- RFC 4188, *Definitions of Managed Objects for Bridges* (BRIDGE-MIB),
  <https://www.rfc-editor.org/rfc/rfc4188.txt>: `dot1dBasePortTable` with `dot1dBasePortIfIndex`,
  `dot1dTpFdbTable` indexed by `dot1dTpFdbAddress`, the port 0 for "not learned", and the five
  status values; the group `dot1dStp` with its priority, designated root, root cost, and root
  port, and `dot1dStpPortTable` with `dot1dStpPortState`; a `BridgeId` of eight octets.
- RFC 4363, *Definitions of Managed Objects for Bridges with Traffic Classes, Multicast Filtering,
  and Virtual LAN Extensions* (Q-BRIDGE-MIB), <https://www.rfc-editor.org/rfc/rfc4363.txt>:
  `dot1qTpFdbTable`, indexed by `dot1qFdbId` and `dot1qTpFdbAddress`, with the same status values;
  `dot1qVlanCurrentTable` with `dot1qVlanFdbId`, indexed by the `TimeFilter` `dot1qVlanTimeMark`
  and `dot1qVlanIndex`. Its status learned(3) says the port was learned and is in use; self(4)
  says the address is one of the device's own. For G-11: `dot1qVlanStaticTable` with its name,
  egress, and untagged columns; the egress and untagged columns of `dot1qVlanCurrentTable`, and
  `dot1qVlanStatus` other(1), permanent(2), and dynamicGvrp(3); `dot1qPortVlanTable` with
  `dot1qPvid`; the bit order of a `PortList`. It defines no trunk and no native VLAN.
- RFC 4318, *Definitions of Managed Objects for Bridges with Rapid Spanning Tree Protocol*
  (RSTP-MIB), <https://www.rfc-editor.org/rfc/rfc4318.txt>: `dot1dStpVersion` with
  stpCompatible(0) and rstp(2). It defines no port role, and no value of `dot1dStpPortState` for
  RSTP's discarding state.
- RFC 2863, *The Interfaces Group MIB* (IF-MIB), <https://www.rfc-editor.org/rfc/rfc2863.txt>:
  `ifStackTable`, indexed by the higher and the lower interface.
- RFC 4293, *Management Information Base for the Internet Protocol (IP)*,
  <https://www.rfc-editor.org/rfc/rfc4293.txt>: `ipNetToPhysicalTable`, version-neutral, indexed by
  interface, address type, and address, its types other, invalid, dynamic, static, and local; and
  `ipNetToMediaTable`, deprecated in its favour, IPv4 alone, without local. Its address type is an
  `InetAddressType`, so a row may be `ipv4z` or `ipv6z`, or of another type.
- RFC 7042, for the documentation range of MAC addresses the tests use.
- IEEE8023-LAG-MIB of IEEE 802.3ad, now 802.1AX, read from the mirror of mibs.observium.org, which
  gives OIDs, indexes, and syntax but no descriptions: `dot3adAggPortTable`, indexed by an
  interface index, with `dot3adAggPortAttachedAggID` and `dot3adAggPortPartnerOperSystemID`.
- The IANA registry of interface types,
  <https://www.iana.org/assignments/ianaiftype-mib>: `ieee8023adLag`, recalled as 161 and not
  re-read for this ADR. The first ticket that reads it checks the number.
- IEEE8021-MSTP-MIB and IEEE8021-Q-BRIDGE-MIB, from the same mirror, for the limits of clause 29.
- The existing readings of the adapter, which send one observation per entry, a table read to its
  end a complete list.
- The step of the SQLite adapter that added the resolved addresses of a device to its stored body
  by a new tag, without a new schema version.

A subagent read RFC 4318 in full and RFC 4188, RFC 4363, and RFC 2863 in part on 2026-12-30. The
review of the plan of API-forwarding-and-resolution-entries confirmed the objects, indexes, and
values of clauses 1 to 16 against the RFC texts. The exact column numbers are read from the RFC
text by the implementing ticket.

## Consequences

- Positive: an operator sees a switch's VLANs, its trunks with their native VLANs, its
  aggregates, and its spanning tree with the device, also where its forwarding table is empty.
- Positive: the lists in force, the pruning, and silence work unchanged for the four kinds.
- Positive: the citations of the old ADR move by the identifier alone, since each clause keeps
  its number.
- Negative: every queried device costs requests more (Q-5). A device without any table costs 11
  requests, three more than the 8 of the old ADR: one each for the static VLAN table, the
  spanning tree port table, and the aggregate port table. Its maps, its current VLAN table, its
  PVIDs, its spanning tree, and its stack table are not read. It also stores four observations
  more, one empty complete list of each new kind. A bridge costs about one request per column per
  GetBulk of rows. The load test after the tickets measures it. A bridge whose forwarding table has
  a row also costs one request each for the current VLAN table and the PVIDs where it has neither,
  and sends one bridge port per port of its map.
- Negative: each entry costs an envelope. A switch with thousands of entries makes each run's batch
  larger, and every changed table is stored whole. The load test measures it again.
- Negative: a bridge whose tables of clause 9 are all empty reads no map and no VLAN, though its
  ports may carry VLANs. No such device is known.
- Negative: a static aggregate that neither IEEE8023-LAG-MIB nor the stack table shows, but only a
  vendor's table, stays unknown. Some vendors call an aggregate a trunk. The glossary keeps the
  two apart.
- Negative: a device under MSTP or PVST+ shows the one instance the BRIDGE-MIB group shows, the
  common one or that of its default VLAN. Its other instances stay unknown.
- Negative: RSTP's discarding state shows as whichever value the device sends, mapped by clause
  27.
- Follow-ups: the use of the four kinds in the topology; MSTP instances; IEEE8021-Q-BRIDGE-MIB
  for a device that gives it alone; the per-VLAN reading of the backlog.

## Enforcement

The tests cite this ADR with `Verifies: API-bridge-and-resolution-entries`:

- The tests that cite API-forwarding-and-resolution-entries for clauses 1 to 16 move to this ADR
  at its acceptance:
  - A test of `core-model` decodes the recorded bytes of both kinds (clause 4), as the test of
    ARC-protobuf-schemas does for every kind.
  - Tests of `crates/adapter-snmp/tests/forwarding.rs`, against the agents of the simulator:
    - `a_forwarding_table_read_to_its_end_is_a_complete_list_of_one_observation_per_entry`
      (clauses 1, 3, 5, 6);
    - `an_empty_forwarding_table_is_one_complete_observation_that_sets_nothing` (clauses 6, 7);
    - `a_forwarding_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered`
      (clause 6);
    - `a_bridge_port_is_read_as_its_interface_index` (clause 9);
    - `a_map_is_read_only_where_its_forwarding_table_has_a_row` (clauses 9, 10);
    - `the_bridge_table_is_read_where_the_vlan_table_has_no_row` (clause 8);
    - `a_filtering_database_of_one_vlan_gives_its_vlan` (clause 10);
    - `a_vlan_under_two_time_marks_counts_once` (clause 10);
    - `each_status_is_sent_by_its_name` (clause 11);
    - `a_forwarding_entry_whose_index_gives_no_mac_address_is_sent_with_mac_empty` (clause 14).
  - Tests of `crates/adapter-snmp/tests/resolution.rs`, against the agents of the simulator:
    - `a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries` (clauses
      2, 3, 5, 6, 12);
    - `the_media_table_is_read_where_the_physical_table_has_no_row` (clause 12);
    - `the_media_table_is_read_where_the_physical_table_has_no_ipv4_row` (clause 12);
    - `an_empty_resolution_table_is_one_complete_observation_that_sets_nothing` (clauses 6, 7);
    - `a_resolution_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered`
      (clause 6);
    - `a_device_without_a_table_costs_eight_requests_and_reads_no_map` (clauses 7, 9, 10, 12),
      which counts the requests the agent sees;
    - `each_type_is_sent_by_its_name` (clause 13);
    - `a_mac_address_of_another_length_is_sent_empty` (clause 14);
    - `an_address_of_another_type_is_sent_empty_and_a_zone_is_dropped` (clause 14).

  The test
  `a_map_is_read_only_where_its_forwarding_table_has_a_row` gains a case for a bridge whose
  forwarding table is empty while its static VLAN table has a row (clauses 9, 10).
- A test of `core-model` decodes the recorded bytes of each kind of clauses 17 to 20 (clauses 4,
  21).
- Tests of `crates/adapter-snmp/tests/`, against the agents of the simulator:
  - for each kind of clauses 17 to 20, a list read to its end is complete, one observation per
    entry (clauses 21 to 28);
  - for each such kind, an empty list is one complete observation that sets nothing;
  - for each such kind, a table cut off makes its list incomplete. A failure says the target
    answered;
  - a VLAN that the static table alone lists is `inactive`, and each status is sent by its name
    (clause 22);
  - a port in the egress and not the untagged list is tagged (clause 23);
  - the first bit of a list is bridge port 1 (clause 23);
  - the stack table is read only where the aggregate port table has no row (clause 26);
  - the stack table is read only where an interface of type 161 is listed (clause 26);
  - each spanning tree port state and each version is sent by its name (clauses 27, 28);
  - a device without any table reads one column of each table of clauses 22, 25, and 27;
  - on such a device, no request reads a map or the current VLAN table (clauses 9, 10);
  - on such a device, no request reads the PVIDs, the group `dot1dStp`, or the stack table
    (clauses 24, 26, 28). The test counts the requests the agent sees.
- A test of `mod-inventory`, from generated observations, lists each kind's entries in force with
  the device, and its aggregates by their aggregate (clause 32).
- A test of `core-model` decides the trunk and its native VLAN (clause 33).
- The architecture test fails on each name of clause 34 in a core crate.
- A test of `adapter-sqlite` reads a device body stored without the new fields and finds each
  empty (clause 35).
- Tests of `crates/app/tests/run.rs` list each field with the device through the REST API
  (clause 36).
- The replay test `crates/adapter-snmp/tests/fuzz_replay.rs` replays the seeds of each target and
  cites this ADR and Q-8 (clauses 16, 31).

**Not mechanically decidable:** that the reader reads no vendor table, no table per VLAN, and no
table of IEEE8021-Q-BRIDGE-MIB or IEEE8021-MSTP-MIB (clauses 8, 29). No test sees a request the
agents do not answer. Review reads the reader.
