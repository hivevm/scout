# Ticket: A MAC address a device holds names that device, and a queried endpoint keeps its
identifier

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. The maintainer
     decided questions 8 and 9 of step 2.1 on 2026-12-27, each by its recommendation a. Every
     value here is a documentation value. -->

## What to build

A MAC address that a queried device holds as its own names that device, so no endpoint shows a
switch or a router twice. An endpoint that is later queried and lists its MAC address at an
interface stays the same device.

- `core-model` holds the lookup of a MAC address: the one device that holds it as a base MAC
  address, a chassis ID, an interface's MAC address, or by a `self` entry of its own forwarding
  list in force; none where several do (API-endpoints-by-learned-mac §5). It sits beside the lookup
  of a device by its identifiers, so that the topology of ticket 03 reads the same.
- The inventory founds and joins nothing for a MAC address the lookup names (clause 5).
- A sighting of a query that no rule of API-devices-merge-by-identifier-strength joins, and whose
  interface lists the `learned-mac` of exactly one endpoint, joins that endpoint, unless a split
  by hand keeps the two apart, and only while the endpoint is known by weak identifiers alone
  (clause 8).
- The entry of `mod-inventory` in `docs/ARCHITECTURE.md` states both, and the known limit that an
  endpoint a queried device shows to be itself by a serial number stays a second device until a
  merge by hand.

## Acceptance criteria

- [ ] Given a queried switch whose interface 2 has the MAC address `00:00:5e:00:53:10`, and
      another switch that learned it, when the inventory derives, then it lists no endpoint of
      that MAC address: `a_mac_address_a_device_holds_as_its_own_founds_no_endpoint` of
      `crates/mod-inventory/tests/endpoints.rs`. The same test covers a base MAC address, a chassis
      ID, and a `self` entry.
- [ ] Given two queried devices whose interfaces both list `00:00:5e:00:53:11`, when another switch
      learned it, then no endpoint is founded and the lookup names neither:
      `a_mac_address_two_devices_hold_as_their_own_names_neither`.
- [ ] Given an endpoint of `00:00:5e:00:53:12`, and a later query at `192.0.2.20` that answers
      with a serial number and lists that MAC address at an interface, when the inventory derives,
      then one device holds both, with the endpoint's identifier:
      `an_endpoint_that_answers_with_its_mac_address_keeps_its_identifier`.
- [ ] Given the same, and a split by hand of the endpoint from the queried device, when it derives,
      then two devices stay: `an_endpoint_split_by_hand_from_a_device_stays_apart`.
- [ ] Given the endpoint of criterion 3 after it joined a device with a serial number, and a second
      query that answers with another serial number and lists the same MAC address, then two
      devices stay:
      `a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart`.
- [ ] Given a test of `core-model` that cites API-endpoints-by-learned-mac, when it runs, then it
      holds the lookup of clause 5 and the rule of clause 2.
- [ ] Given each new test, the line above it cites `Verifies: API-endpoints-by-learned-mac G-5`.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, and `cargo test -p mod-inventory --test identity` passes unchanged.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md
      schema/` shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/core-model/src/` (the lookup beside the one of a device by its identifiers,
  `kinds.rs`), `crates/mod-inventory/src/identity.rs`, `crates/mod-inventory/src/sighting.rs`,
  `crates/mod-inventory/tests/endpoints.rs`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-endpoints-by-learned-mac.md` clauses 5 and 8;
  `docs/adr/API-devices-merge-by-identifier-strength.md`
  clauses 8, 9, 14, 22 and its *Out of scope*.
- Glossary: identifier, sighting, endpoint, alias.
- The golden path: clause 9's tests of `identity.rs`, such as
  `a_device_known_by_its_address_keeps_its_identifier_when_it_answers_with_a_serial_number`.
- The seam: the inventory's `Deriver`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/01-a-learned-mac-address-founds-an-endpoint.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 7, a search and `nuc gate` the rest.
- The scope is one lookup of `core-model` and two rules of the inventory. A wrong result costs one
  revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a device twice, a merge the identity tests forbid, or one of those tests
  failing. Criteria 1 and 3, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-endpoints-by-learned-mac back or superseded it, or its text changed since the plan landed on
  `main` other than by its flip to accepted, where a test of `identity.rs` has to change an
  assertion, where the rule of clause 8 contradicts a clause of
  API-devices-merge-by-identifier-strength, or where `nuc gate` is still red after three attempts at
  one cause.
