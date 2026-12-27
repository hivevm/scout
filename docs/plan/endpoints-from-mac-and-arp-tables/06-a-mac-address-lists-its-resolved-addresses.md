# Ticket: Each MAC address lists the IP addresses the resolution tables resolve to it

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-10.
     Point 6 of the maintainer's answers; questions 7, 10, and 11 of step 2.1 are drafted with
     their recommendations. Every value here is a documentation value. -->

## What to build

A run reads the resolution table of every device it queries, IPv4 and IPv6, and each device or
endpoint lists the addresses resolved to its MAC addresses, apart from the addresses it holds.

- The kind `net.resolution/1` with its schema, its recorded bytes, and its constant
  (clauses 2 to 4 of API-forwarding-and-resolution-entries).
- The agents of the simulator serve `ipNetToPhysicalTable` and `ipNetToMediaTable` (clause 15). The
  reader reads the first, else the second, one observation per entry, and maps each type; a MAC
  address of another length is sent empty (clauses 5 to 7, 12 to 14). A fuzz target per table
  (clause 16).
- The inventory reads the dynamic and static entries in force: a MAC address no device holds
  founds an endpoint, as a forwarding entry does (clauses 3, 4 of API-endpoints-by-learned-mac).
  Each device
  lists each address resolved to one of its MAC addresses, with that MAC address and its evidence,
  apart from the addresses it holds; such an address recognizes no device (clause 9). An address
  outside the allowed ranges is listed too. A run queries none of them.
- `Device` of `core-model` gains the resolved addresses; the stores keep them, and the REST list
  of devices shows them. The SQLite store keeps them as a new field of the stored body of a
  device, which a body of the version before decodes as empty, without a schema version.
- No resolution entry makes a link (clause 10).
- The glossary gains *Resolution entry*. The entries of `adapter-snmp`, `mod-inventory`, and
  `core-model` in `docs/ARCHITECTURE.md` say what they read and list.

## Acceptance criteria

- [ ] Given an agent whose `ipNetToPhysicalTable` holds `192.0.2.30` and `2001:db8::30` resolved to
      `00:00:5e:00:53:30`, when read, then two complete `net.resolution/1` observations carry them,
      with their interface and type:
      `a_resolution_table_read_to_its_end_is_a_complete_list_of_ipv4_and_ipv6_entries` of
      `crates/adapter-snmp/tests/resolution.rs`.
- [ ] Given an agent with an empty physical table and a media table of one entry, when read, then
      that entry is sent: `the_media_table_is_read_where_the_physical_table_has_no_row`.
- [ ] Given entries of each type, then each is sent by its name: `each_type_is_sent_by_its_name`.
- [ ] Given an entry whose physical address has five bytes, then it is sent with `mac` empty:
      `a_mac_address_of_another_length_is_sent_empty`.
- [ ] Given a resolution entry of `192.0.2.30` to the endpoint's MAC address, and one of
      `198.51.100.30` outside the allowed ranges, when the inventory derives, then the endpoint
      lists both as resolved, each with its MAC address and evidence, and neither among the
      addresses it holds:
      `a_device_lists_the_addresses_resolved_to_its_mac_address_apart_from_its_own` of
      `crates/mod-inventory/tests/endpoints.rs`.
- [ ] Given a weak device asked at `192.0.2.31`, and a resolution entry of `192.0.2.31` to an
      endpoint's MAC address, then the endpoint and the device stay two:
      `a_resolved_address_recognizes_no_device`.
- [ ] Given entries of the types `invalid`, `local`, and `other`, and forwarding entries that are
      not learned, then none founds an endpoint:
      `only_learned_forwarding_entries_and_dynamic_or_static_resolution_entries_count`.
- [ ] Given a router's resolution entries and no forwarding entry, when the topology derives, then
      no link: `a_resolution_entry_makes_no_link` of `crates/mod-topology/tests/forwarding.rs`.
- [ ] Given a run over a router agent of the simulator, wired by `app`, then `GET /api/v1/devices`
      lists the endpoint with its resolved addresses:
      `a_run_over_a_router_lists_the_addresses_it_resolves` of `crates/app/tests/run.rs`.
- [ ] Given the recorded bytes of `net.resolution/1`, the test of `core-model` decodes them; the
      fuzz replay test replays the seeds of both new targets.
- [ ] Given each new test, the line above it cites API-forwarding-and-resolution-entries,
      API-endpoints-by-learned-mac, or ARC-links-derived-from-forwarding-tables, with G-10.
- [ ] Given the change, `git diff origin/main...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows nothing,
      and `nuc gate` passes.

## Read first

- Touches: `schema/scout/net/resolution/v1/`, `crates/core-model/src/kinds.rs`,
  `crates/core-model/src/device.rs`, `crates/adapter-snmp/src/`,
  `crates/adapter-snmp/tests/resolution.rs`, `crates/fuzz/`, `crates/mod-inventory/src/`,
  `crates/mod-inventory/tests/endpoints.rs`, `crates/mod-topology/tests/forwarding.rs`,
  `crates/adapter-sqlite/src/`, `crates/adapter-memory/`, `crates/adapter-rest/src/json.rs`,
  `crates/app/tests/run.rs`, `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`.
- `docs/adr/API-forwarding-and-resolution-entries.md` clauses 2, 12 to 16;
  `docs/adr/API-endpoints-by-learned-mac.md` clauses 3, 4, 9, 10.
- RFC 4293 for `ipNetToPhysicalTable` and `ipNetToMediaTable`: read each arc and index from the
  RFC text.
- The golden path: ticket 01's forwarding reading and endpoint, and the reading of IP-MIB's
  address table.
- The seams: the reader against the agents; the inventory's `Deriver`; the REST API of a run.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/02-a-mac-address-a-device-holds-names-that-device.md
- docs/plan/endpoints-from-mac-and-arp-tables/03-an-endpoint-at-an-access-port-is-a-derived-link.md

## Mode

unattended once API-forwarding-and-resolution-entries, API-endpoints-by-learned-mac, and
ARC-links-derived-from-forwarding-tables are accepted. The conditions of
NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 11, a search and `nuc gate` the last.
- The scope is a new kind, a new reading, and a list of a device. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a missing or extra address, a device recognized by a resolved address,
  or a test of the identity rules failing. Criteria 1, 5, and 6, seen to fail before the change,
  prove it right.
- Stop: the session writes what it found into this ticket and hands off where one of the three
  ADRs is still proposed, where the SQLite store needs a schema version for the resolved
  addresses, where a test of `identity.rs` has to change an assertion, or where `nuc gate` is
  still red after three attempts at one cause.
