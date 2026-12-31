# API-forwarding-and-resolution-entries: The SNMP reader sends each entry of a forwarding table and of a resolution table as one observation of the reporting device, a table read to its end a complete list

- **Status:** ⚪ superseded by API-bridge-and-resolution-entries
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/topology/forwarding/v1/`, `schema/scout/net/resolution/v1/`, the kinds of `crates/core-model/src/kinds.rs`, the reading of BRIDGE-MIB, Q-BRIDGE-MIB, and IP-MIB in `crates/adapter-snmp/`, the agents of the simulator in `crates/adapter-snmp/src/simulator.rs`, the fuzz targets of those readings in `crates/fuzz/`

## Context

The spec endpoints-from-mac-and-arp-tables serves G-9, G-10, and G-7. Each needs two tables that
switches and routers give by SNMP, which the system does not read yet:

- the forwarding table of a bridge: which MAC address it learned at which port, in which VLAN;
- the resolution table of a router or a host: which IP address resolves to which MAC address, at
  which interface. In IPv4 that is ARP, in IPv6 Neighbor Discovery.

The maintainer decided on 2026-12-27:

- standard MIBs first, BRIDGE-MIB and Q-BRIDGE-MIB. The per-VLAN reading of one vendor's
  BRIDGE-MIB, by a community or a v3 context per VLAN, is out. It is a backlog entry and a known
  limit (point 3);
- the resolution table is read from `ipNetToPhysicalTable`, for IPv4 and IPv6, with a fallback to
  `ipNetToMediaTable` (point 6);
- the simulator generates the tables first. A recording of the Zyxel follows with the human
  (point 5).

The forces:

- **Q-4**: no protocol name in the core. An observation kind may name the domain concept
  ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)). "Forwarding" and "resolution" are
  concepts; BRIDGE-MIB, ARP, and Neighbor Discovery are their sources.
- **Q-8**: every parser of device data rejects malformed input without a crash. Each new reading
  is such a parser.
- **Q-2**: the reader only reads.
- **G-17** and [API-lists-in-force-by-order](API-lists-in-force-by-order.md): a table read to its
  end is a complete list, and only a complete list removes entries. A table cut off only adds.
- [ARC-protobuf-schemas](ARC-protobuf-schemas.md): one package per kind and version, recorded
  bytes for each, payloads kept as sent.
- [ARC-topology-derives-after-the-inventory §6](ARC-topology-derives-after-the-inventory.md): the
  repository's key stays scope, subject, and kind. The observations of one subject and run come
  in one batch.
- A bridge port is not an interface index. BRIDGE-MIB maps it to one by `dot1dBasePortIfIndex`.
- Q-BRIDGE-MIB keys its table by a filtering database. `dot1qVlanFdbId` of the current VLAN table
  maps each VLAN to one.
- **Q-5**: a switch may hold thousands of entries. One envelope per entry costs bytes per run.

The maintainer decided questions 1, 5, and 12 of the spec on 2026-12-27, each by its
recommendation a (point 16). On the same day, after the review of the plan, the maintainer decided
that the media table is also read where the physical table holds no IPv4 row (point 10). The
maintainer also decided that this ADR stays one (point 15).

## Decision

We will send each entry of a forwarding or resolution table as one observation of its device.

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
     says the target answered ([API-lists-in-force-by-order §2](API-lists-in-force-by-order.md)).
7. A table that answers no row must count as read to its end with no entry, as a neighbour table
   does.
   - A device that gives no forwarding table thus sends the empty complete list of clause 6.

**The forwarding table.**

8. The reader must read the forwarding table from `dot1qTpFdbTable` of Q-BRIDGE-MIB.
   - Where that table has no row, the reader must read `dot1dTpFdbTable` of BRIDGE-MIB.
   - The reader must not read a table of a vendor's MIB, nor a table per VLAN by a community or a
     context.
9. The reader must map each bridge port to its interface index by `dot1dBasePortIfIndex`.
   - The reader must read that map only where its forwarding table has a row.
   - A bridge port the device maps to no interface must keep its number and set
     `interface_index` to 0.
10. The reader must set `vlan` from `dot1qVlanFdbId`, where exactly one VLAN maps to the entry's
    filtering database. Otherwise it must set 0.
    - The reader must read `dot1qVlanCurrentTable` only where `dot1qTpFdbTable` has a row.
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

**Out of scope:**

- what the inventory and the topology derive from the entries, which their own ADRs decide;
- the per-VLAN reading of one vendor's BRIDGE-MIB, which the backlog holds;
- the forwarding tables of a vendor's MIB, and the tables of a firewall's sessions;
- the VLAN table of G-11, beyond the map of clause 10;
- the order in which the reader reads its tables, beyond clauses 8 and 12.

The ADR holds two decisions of different lifetimes. One is the kinds and lists of clauses 1 to 7.
The other is the MIBs read in clauses 8 to 13. The maintainer kept them together on 2026-12-27
(point 15). A later vendor table supersedes clauses 8 to 13 alone. The kinds of clauses 1 to 7
stay.

## Latitude

- Which columns the reader reads beyond those the clauses name. Each needs no ADR.
- The names of the fuzz targets. They need no ADR.

## Alternatives considered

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
- **Every map read on every device** — two requests more on each device without a bridge table,
  for a map that maps nothing.
- **Two kinds per family, one for ARP and one for Neighbor Discovery** — a protocol name in the
  core, and the same rule twice.

## Sources / Prior art

- RFC 4188, *Definitions of Managed Objects for Bridges* (BRIDGE-MIB),
  <https://www.rfc-editor.org/rfc/rfc4188.txt>: `dot1dBasePortTable` with `dot1dBasePortIfIndex`,
  `dot1dTpFdbTable` indexed by `dot1dTpFdbAddress`, the port 0 for "not learned", and the five
  status values.
- RFC 4363, *Definitions of Managed Objects for Bridges with Traffic Classes, Multicast Filtering,
  and Virtual LAN Extensions* (Q-BRIDGE-MIB), <https://www.rfc-editor.org/rfc/rfc4363.txt>:
  `dot1qTpFdbTable`, indexed by `dot1qFdbId` and `dot1qTpFdbAddress`, with the same status values;
  `dot1qVlanCurrentTable` with `dot1qVlanFdbId`, indexed by the `TimeFilter` `dot1qVlanTimeMark`
  and `dot1qVlanIndex`. Its status learned(3) says the port was learned and is in use; self(4)
  says the address is one of the device's own.
- RFC 4293, *Management Information Base for the Internet Protocol (IP)*,
  <https://www.rfc-editor.org/rfc/rfc4293.txt>: `ipNetToPhysicalTable`, version-neutral, indexed by
  interface, address type, and address, its types other, invalid, dynamic, static, and local; and
  `ipNetToMediaTable`, deprecated in its favour, IPv4 alone, without local. Its address type is an
  `InetAddressType`, so a row may be `ipv4z` or `ipv6z`, or of another type.
- RFC 7042, for the documentation range of MAC addresses the tests use.
- The existing readings of the adapter: the neighbour tables of LLDP-MIB, sent one observation per
  neighbour, a table read to its end a complete list.

The review of the plan confirmed the objects, indexes, and values above against the RFC texts. The
exact column numbers of each table are read from the RFC text by the implementing ticket.

## Consequences

- Positive: the inventory and the topology read entries in the vocabulary of the domain. A second
  source of forwarding entries, such as a controller's API, sends the same kind.
- Positive: the lists in force, the pruning, and silence work unchanged.
- Negative: each entry costs an envelope. A switch with thousands of entries makes each run's batch
  larger, and every changed table is stored whole. The load test measures it again.
- Negative: every queried device costs requests more, also one without a table (Q-5). Each column
  is a walk by GetBulk, so an empty table costs one request per column read. A device without any
  table costs eight requests more: two columns each of the two forwarding tables and of the two
  resolution tables. Its maps are not read (clauses 9, 10). Such a device also stores two
  observations more, one empty complete list of each kind. A test counts the eight requests
  against an agent of the simulator that serves no table. A table of n rows costs about n divided
  by the rows of one GetBulk, per column, and its maps. Every request goes through the paced
  session, so the rate of Q-2 holds.
- Negative: one vendor's switches give the forwarding table of the default VLAN alone without the
  per-VLAN reading. Their endpoints in other VLANs stay unknown. The spec states it as a known
  limit.
- Follow-ups: the per-VLAN reading of that vendor; the load test with the tables; the VLAN table
  of G-11.

## Enforcement

The tests cite this ADR with `Verifies: API-forwarding-and-resolution-entries`:

- A test of `core-model` decodes the recorded bytes of both kinds (clause 4), as the test of
  ARC-protobuf-schemas does for every kind.
- Tests of `crates/adapter-snmp/tests/forwarding.rs`, against the agents of the simulator:
  - `a_forwarding_table_read_to_its_end_is_a_complete_list_of_one_observation_per_entry` (clauses
    1, 3, 5, 6);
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
  - `a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries` (clauses 2,
    3, 5, 6, 12);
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
- The replay test `crates/adapter-snmp/tests/fuzz_replay.rs` replays the seeds of each target and
  cites this ADR and Q-8 (clause 16).

**Not mechanically decidable:** that the reader reads no vendor table and no table per VLAN
(clause 8). No test sees a request the agents do not answer. Review reads the reader.
