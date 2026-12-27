# Ticket: Each device lists the IP addresses the resolution entries resolve to its MAC addresses

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Serves G-10.
     Round 1 of the review cut the former ticket 06 in two: ticket 06 is the reading, this ticket
     the list of a device. The maintainer decided questions 7, 10, and 11 of step 2.1 on
     2026-12-27, each by its recommendation a. Every value here is a documentation value. -->

## What to build

Each device or endpoint lists the addresses resolved to its MAC addresses, apart from the
addresses it holds, and a MAC address of a resolution entry that no device holds founds an
endpoint.

- The inventory reads the dynamic and static entries in force: a MAC address no device holds
  founds an endpoint, as a forwarding entry does (clauses 3, 4 of API-endpoints-by-learned-mac).
- Each device lists each address resolved to one of its MAC addresses, with that MAC address and
  its evidence, apart from the addresses it holds; such an address recognizes no device, and it is
  listed only while an entry in force resolves it (clause 9). An address outside the allowed
  ranges is listed too. A run queries none of them.
- `Device` of `core-model` gains the resolved addresses; the stores keep them, and the REST list
  of devices shows them. The SQLite store keeps them as a new field of the stored body of a
  device, which a body of the version before decodes as empty, without a schema version.
- No resolution entry makes a link (clause 10).
- The entries of `mod-inventory` and `core-model` in `docs/ARCHITECTURE.md` say what they read and
  list.

## Acceptance criteria

- [ ] Given a resolution entry of `192.0.2.30` to the endpoint's MAC address, and one of
      `198.51.100.30` outside the allowed ranges, when the inventory derives, then the endpoint
      lists both as resolved, each with its MAC address and evidence, and neither among the
      addresses it holds:
      `a_device_lists_the_addresses_resolved_to_its_mac_address_apart_from_its_own` of
      `crates/mod-inventory/tests/endpoints.rs`.
- [ ] Given a queried device whose interface holds `00:00:5e:00:53:32` as its MAC address, and a
      resolution entry of `192.0.2.32` to that MAC address, when the inventory derives, then that
      device lists `192.0.2.32` as resolved, apart from the addresses it holds, and no endpoint is
      founded: `a_queried_device_lists_the_addresses_resolved_to_its_interfaces_mac_address`.
- [ ] Given an endpoint split by hand from a queried device that holds the endpoint's MAC address
      `00:00:5e:00:53:34` as its own, and a resolution entry of `192.0.2.34` to that MAC address,
      when the inventory derives, then the device lists `192.0.2.34` as resolved and the endpoint
      lists no resolved address:
      `an_endpoint_whose_mac_address_a_device_holds_as_its_own_lists_no_resolved_address`.
- [ ] Given the entry of criterion 1 leaves the resolution list in force, when the inventory
      derives, then the endpoint lists the address no longer:
      `a_resolved_address_goes_with_its_entry`.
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
- [ ] Given each new test, the line above it cites API-endpoints-by-learned-mac with G-10, and the
      run cites API-forwarding-and-resolution-entries too.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/core-model/src/device.rs`, `crates/mod-inventory/src/`,
  `crates/mod-inventory/tests/endpoints.rs`, `crates/mod-topology/tests/forwarding.rs`,
  `crates/adapter-sqlite/src/`, `crates/adapter-memory/`, `crates/adapter-rest/src/json.rs`,
  `crates/app/tests/run.rs`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-endpoints-by-learned-mac.md` clauses 3, 4, 5, 8, 9, 10;
  `docs/adr/API-devices-merge-by-identifier-strength.md` clauses 8, 9.
- Glossary: device, endpoint, resolution entry, sighting.
- The golden path: ticket 01's endpoint from a forwarding entry, and the addresses a device holds
  through `Device`, the stores, and the REST list, and ticket 02's
  `an_endpoint_split_by_hand_from_a_device_stays_apart` for the split.
- The seams: the inventory's `Deriver`; the REST API of a run.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/02-a-mac-address-a-device-holds-names-that-device.md
- docs/plan/endpoints-from-mac-and-arp-tables/03-an-endpoint-at-an-access-port-is-a-derived-link.md
- docs/plan/endpoints-from-mac-and-arp-tables/06-the-reader-reads-the-resolution-table.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 9, a search and `nuc gate` the last.
- The scope is one rule of the inventory and one field of `Device` through two stores and the
  REST list. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a missing or extra address, an address kept after its entry left, a
  device recognized by a resolved address, or a test of the identity rules failing. Criteria 1,
  2, and 5, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-forwarding-and-resolution-entries, API-endpoints-by-learned-mac, or
  ARC-links-derived-from-forwarding-tables back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted, where the SQLite store needs a schema version
  for the resolved addresses, where a test of `identity.rs` has to change an assertion, or where
  `nuc gate` is still red after three attempts at one cause.
