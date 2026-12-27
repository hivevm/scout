# API-forwarding-and-resolution-entries: The SNMP reader sends each entry of a forwarding table and of a resolution table as one observation of the reporting device, a table read to its end a complete list

- **Status:** 🟡 proposed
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

Questions 1, 5, and 12 of the spec were drafted with their recommendations, as the spec marks.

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
7. A device that answers neither table of a kind must send no observation of that kind.
   - Its lists of that kind stay as they were.

**The forwarding table.**

8. The reader must read the forwarding table from `dot1qTpFdbTable` of Q-BRIDGE-MIB.
   - Where that table has no row, the reader must read `dot1dTpFdbTable` of BRIDGE-MIB.
   - The reader must not read a table of a vendor's MIB, nor a table per VLAN by a community or a
     context.
9. The reader must map each bridge port to its interface index by `dot1dBasePortIfIndex`.
   - A bridge port the device maps to no interface must keep its number and set
     `interface_index` to 0.
10. The reader must set `vlan` from `dot1qVlanFdbId`, where exactly one VLAN maps to the entry's
    filtering database. Otherwise it must set 0.
11. The reader must map each status of the MIB to its value of clause 1:
    - learned(3) to `learned`, self(4) to `self`, mgmt(5) to `static`, and invalid(2) to `invalid`;
    - every other value to `other`.

    The reader must send every entry, whatever its status.

**The resolution table.**

12. The reader must read the resolution table from `ipNetToPhysicalTable` of IP-MIB, for IPv4 and
    IPv6.
    - Where that table has no row, the reader must read `ipNetToMediaTable`, for IPv4.
13. The reader must map each type of the MIB to its value of clause 2:
    - dynamic, static, local, and invalid to their names;
    - every other value to `other`.

    The reader must send every entry, whatever its type.
14. An entry whose MAC address has not six bytes must be sent with `mac` empty.

**The simulator and the parsers.**

15. The agents of the simulator must serve the four tables and the two maps of clauses 8 to 12 from
    what a test gives them.
16. `crates/fuzz` must hold a target for the decoding of each table of clauses 8 and 12, through
    the seam of the adapter's feature `fuzzing`
    ([OPS-rust-toolchain-gated-by-nuc §10](OPS-rust-toolchain-gated-by-nuc.md)).

**Out of scope:**

- what the inventory and the topology derive from the entries, which their own ADRs decide;
- the per-VLAN reading of one vendor's BRIDGE-MIB, which the backlog holds;
- the forwarding tables of a vendor's MIB, and the tables of a firewall's sessions;
- the VLAN table of G-11, beyond the map of clause 10;
- the order in which the reader reads its tables, beyond clauses 8 and 12.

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
- **Two kinds per family, one for ARP and one for Neighbor Discovery** — a protocol name in the
  core, and the same rule twice.

## Sources / Prior art

- RFC 4188, *Definitions of Managed Objects for Bridges* (BRIDGE-MIB): `dot1dBasePortTable`,
  `dot1dTpFdbTable`, its status column.
- RFC 4363, *Definitions of Managed Objects for Bridges with Traffic Classes, Multicast Filtering,
  and Virtual LAN Extensions* (Q-BRIDGE-MIB): `dot1qTpFdbTable`, indexed by `dot1qFdbId` and
  `dot1qTpFdbAddress`; `dot1qVlanCurrentTable` with `dot1qVlanFdbId`. Its status learned(3) says
  the port was learned and is in use; self(4) says the address is one of the device's own.
  Consulted through <https://mibs.observium.org/object/Q-BRIDGE-MIB/dot1qTpFdbStatus> and the
  text of the module at
  <https://git.stg.centos.org/source-git/libsmi/raw/c8/f/mibs/ietf/Q-BRIDGE-MIB>.
- RFC 4293, *Management Information Base for the Internet Protocol (IP)*
  (<https://rfc-editor.org/rfc/rfc4293.html>): `ipNetToPhysicalTable`, version-neutral, and
  `ipNetToMediaTable`, deprecated in its favour.
- RFC 7042, for the documentation range of MAC addresses the tests use.
- The existing readings of the adapter: the neighbour tables of LLDP-MIB, sent one observation per
  neighbour, a table read to its end a complete list.

The exact column numbers of each table are read from the RFC text by the implementing ticket. This
session confirmed the tables and the status values through the sources above, not each arc.

## Consequences

- Positive: the inventory and the topology read entries in the vocabulary of the domain. A second
  source of forwarding entries, such as a controller's API, sends the same kind.
- Positive: the lists in force, the pruning, and silence work unchanged.
- Negative: each entry costs an envelope. A switch with thousands of entries makes each run's batch
  larger, and every changed table is stored whole. The load test measures it again.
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
  - `an_empty_forwarding_table_is_one_complete_observation_that_sets_nothing` (clause 6);
  - `a_forwarding_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered`
    (clause 6);
  - `a_device_without_a_forwarding_table_sends_no_forwarding_observation` (clause 7);
  - `a_bridge_port_is_read_as_its_interface_index` (clause 9);
  - `the_bridge_table_is_read_where_the_vlan_table_has_no_row` (clause 8);
  - `a_filtering_database_of_one_vlan_gives_its_vlan` (clause 10);
  - `each_status_is_sent_by_its_name` (clause 11).
- Tests of `crates/adapter-snmp/tests/resolution.rs`, against the agents of the simulator:
  - `a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries` (clauses 2,
    3, 5, 6, 12);
  - `the_media_table_is_read_where_the_physical_table_has_no_row` (clause 12);
  - `each_type_is_sent_by_its_name` (clause 13);
  - `a_mac_address_of_another_length_is_sent_empty` (clause 14).
- The replay tests of the fuzz targets cite this ADR and Q-8 (clause 16).

**Not mechanically decidable:** that the reader reads no vendor table and no table per VLAN
(clause 8). No test sees a request the agents do not answer. Review reads the reader.
