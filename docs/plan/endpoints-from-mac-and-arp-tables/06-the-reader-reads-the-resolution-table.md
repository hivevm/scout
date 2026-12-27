# Ticket: The reader reads the resolution table of each device it queries

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-10.
     Points 6 and 10 of the maintainer's answers. Round 1 of the review cut the former ticket 06
     in two: this ticket is the reading, ticket 12 the list of a device. Every value here is a
     documentation value. -->

## What to build

A run reads the resolution table of every device it queries, IPv4 and IPv6, and sends one
`net.resolution/1` observation per entry. Nothing derives from the entries yet; ticket 12 lists
them on each device.

- The kind `net.resolution/1` with its schema, its recorded bytes, and its constant
  (clauses 2 to 4 of API-forwarding-and-resolution-entries).
- The agents of the simulator serve `ipNetToPhysicalTable` and `ipNetToMediaTable` (clause 15).
- The reader reads the physical table, and also the media table where the physical table holds
  no IPv4 row, one observation per entry, a table read to its end a complete list (clauses 5 to
  7, 12).
- It maps each type (clause 13). A MAC address of another length is sent empty; an address that
  is neither IPv4 nor IPv6 is sent with `address` empty, and a zoned address without its zone
  (clause 14).
- A fuzz target per table, through the seam of the feature `fuzzing`, with seeds, replayed by the
  replay test of ticket 01 (clause 16).
- The glossary gains *Resolution entry*. The entry of `adapter-snmp` in `docs/ARCHITECTURE.md`
  names the tables and the fuzz targets.

## Acceptance criteria

- [ ] Given an agent whose `ipNetToPhysicalTable` holds `192.0.2.30` and `2001:db8::30` resolved to
      `00:00:5e:00:53:30`, when read, then two complete `net.resolution/1` observations carry them,
      with their interface and type:
      `a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries` of
      `crates/adapter-snmp/tests/resolution.rs`.
- [ ] Given an agent with an empty physical table and a media table of one entry, when read, then
      that entry is sent: `the_media_table_is_read_where_the_physical_table_has_no_row`.
- [ ] Given an agent whose physical table holds `2001:db8::31` alone and whose media table holds
      `192.0.2.31`, when read, then both entries are sent:
      `the_media_table_is_read_where_the_physical_table_has_no_ipv4_row`.
- [ ] Given entries of each type, then each is sent by its name: `each_type_is_sent_by_its_name`.
- [ ] Given an entry whose physical address has five bytes, then it is sent with `mac` empty:
      `a_mac_address_of_another_length_is_sent_empty`.
- [ ] Given an entry of the address type `dns`, and one of `ipv6z` at `fe80::30` with a zone, when
      read, then the first is sent with `address` empty and the second as `fe80::30`:
      `an_address_of_another_type_is_sent_empty_and_a_zone_is_dropped`.
- [ ] Given the recorded bytes of `net.resolution/1`, the test of `core-model` decodes them; the
      fuzz replay test replays the seeds of both new targets.
- [ ] Given each new test, the line above it cites `Verifies: API-forwarding-and-resolution-entries`
      with G-10, and the replay test cites Q-8 too.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md crates/mod-inventory/`
      shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `schema/scout/net/resolution/v1/`, `crates/core-model/src/kinds.rs`,
  `crates/core-model/` (the test of the recorded bytes), `crates/adapter-snmp/src/` (the reader,
  `mib.rs`, `simulator.rs`, `fuzzing.rs`), `crates/adapter-snmp/tests/resolution.rs`,
  `crates/adapter-snmp/tests/fuzz/`, `crates/adapter-snmp/tests/fuzz_replay.rs`, `crates/fuzz/`,
  `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`.
- `docs/adr/API-forwarding-and-resolution-entries.md` clauses 2 to 7, 12 to 16;
  `docs/adr/OPS-rust-toolchain-gated-by-nuc.md` clauses 10, 14.
- RFC 4293 for `ipNetToPhysicalTable` and `ipNetToMediaTable`: read each arc and index from the
  RFC text. The address type is an `InetAddressType`.
- The golden path: ticket 01's forwarding reading and its fuzz target, and the reading of IP-MIB's
  address table.
- The seam: the reader through its tests against the agents.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/04-the-vlan-table-gives-each-entry-its-vlan.md

## Mode

unattended once API-forwarding-and-resolution-entries is accepted. The conditions of
NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 8, a search and `nuc gate` the last.
- The scope is a new kind, a new reading of one adapter, its simulator, and two fuzz targets. A
  wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a missing or extra entry, a wrong type, or an address kept with its
  zone. Criteria 1, 3, and 6, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where
  API-forwarding-and-resolution-entries is still proposed, where the RFC text names an object
  differently from the ADR, or where `nuc gate` is still red after three attempts at one cause.
