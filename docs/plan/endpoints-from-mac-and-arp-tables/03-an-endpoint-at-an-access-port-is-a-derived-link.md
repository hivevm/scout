# Ticket: An endpoint at an access port is a derived link

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. The maintainer
     decided questions 3, 4, and 13 of step 2.1 on 2026-12-27, each by its recommendation a, and
     that a derived link whose end did not answer is stale (point 14). Every value here is a
     documentation value. -->

## What to build

The topology derives a link from each endpoint to the switch port it was learned at, where that
port is no uplink and nothing is in doubt. The link is in the new state `derived`, names its
entries, and is listed by the API.

- `State` of `core-model` gains `Derived`. The SQLite store keeps it as the number 6 without a new
  schema version, the memory store keeps it, and the REST list shows `derived`
  (ARC-links-derived-from-forwarding-tables §1).
- `mod-topology` reads the learned forwarding entries in force, finds each MAC address's device by
  the lookup of ticket 02, else the endpoint that holds its `learned-mac` (clause 2). A forwarding
  device holds an observation that sets a MAC address; an empty complete list makes none
  (clause 3).
- A port is an uplink where a neighbour report is in force, or where the switch learned another
  forwarding device (clause 4).
- A link from the switch's port to an endpoint, the endpoint's end naming no port, where no other
  forwarding device learned it at a port that is no uplink (clause 5). Each endpoint linked at a
  port is
  a neighbour of the port; more than one makes it shared (clause 6).
- The evidence is the entries (clause 9). A link set by hand wins at its port (clause 10). No
  derived link
  between two devices that reports already link (clause 11). A silent switch makes it stale (clause
  1).
- The entry of `mod-topology` in `docs/ARCHITECTURE.md` and the glossary's *Link* name the state;
  the glossary gains *Uplink*.

## Acceptance criteria

- [ ] Given switch A that learned the endpoint E at interface 5, when the topology derives, then it
      lists one link A port 5 to E in the state `Derived` with the entry as evidence:
      `an_endpoint_learned_at_an_access_port_is_a_derived_link_with_its_entry_as_evidence` of
      `crates/mod-topology/tests/forwarding.rs`.
- [ ] Given a queried device whose forwarding list in force is the empty complete list, learned by
      A at port 5, then it gets its derived link:
      `a_device_with_an_empty_forwarding_list_is_no_forwarding_device`.
- [ ] Given an LLDP report of A at port 5 in force, then no derived link is at port 5:
      `a_port_with_a_neighbour_report_gives_no_derived_link`.
- [ ] Given A learned switch B's own MAC address at port 1 and E at port 1, then no endpoint link is
      at port 1: `a_port_that_learned_another_switch_is_an_uplink_and_gives_no_endpoint_link`.
- [ ] Given two endpoints at A port 6, then two derived links, and the port is listed shared:
      `two_endpoints_at_one_access_port_are_two_links_and_the_port_is_shared`.
- [ ] Given E learned at access ports of A and of C, then no link of E:
      `an_endpoint_at_two_access_ports_gives_no_link`.
- [ ] Given an entry whose MAC address names no device, then no link:
      `an_entry_whose_mac_names_no_device_gives_no_link`.
- [ ] Given a `static` and a `self` entry, then neither places anything:
      `a_static_or_self_entry_places_nothing`. (The reader sends `static` from ticket 01 on; the
      test builds both entries itself.)
- [ ] Given A silent by its failure list in force, then the derived link is stale:
      `a_derived_link_at_a_silent_switch_is_stale`.
- [ ] Given a link set by hand at A port 5, then the derived link at port 5 is not listed:
      `a_link_set_by_hand_wins_over_a_derived_link_at_its_port`.
- [ ] Given A and B linked by LLDP at other ports, and A learned B at an access port, then no
      derived link of A and B: `two_devices_linked_by_reports_get_no_derived_link`.
- [ ] Given the topology in `app` against both adapters, when a later batch derives the scope anew,
      then the derived link stays listed and derived; the REST link list shows `"state":
      "derived"`. The tests `a_derived_link_stays_derived_after_a_later_batch` of
      `crates/app/tests/topology.rs` and `a_derived_link_is_listed_as_derived` of
      `crates/app/tests/rest.rs` decide it.
- [ ] Given each new test, the line above it cites
      `Verifies: ARC-links-derived-from-forwarding-tables G-9 Q-3`.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0; `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing; `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/core-model/src/topology.rs`, `crates/mod-topology/src/`,
  `crates/mod-topology/tests/forwarding.rs`, `crates/adapter-sqlite/src/topology.rs` (the state
  number), `crates/adapter-memory/`, `crates/adapter-rest/src/json.rs`,
  `crates/app/tests/topology.rs`, `crates/app/tests/rest.rs`, `docs/ARCHITECTURE.md`,
  `docs/GLOSSARY.md`.
- `docs/adr/ARC-links-derived-from-forwarding-tables.md`, whole;
  `docs/adr/ARC-hand-set-links-are-corrections.md`
  clauses 5 and 6, the precedent of a state stored as a number.
- Glossary: link, shared port, stale, endpoint.
- The golden path: the tests of the links in `links.rs` and their helpers, and the state `ByHand`
  through every layer.
- The seam: the topology's `Deriver`; the tests of `app` against both adapters.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/02-a-mac-address-a-device-holds-names-that-device.md

## Mode

unattended. The flip of ARC-links-derived-from-forwarding-tables to accepted follows this ticket
(point 31). The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 13, a search and `nuc gate` the last.
- The scope is one new rule of the topology, one state through the stores and the REST list. No
  schema version and no schema changes. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a derived link where a report stands, a confirmed state, or an existing
  test of the links failing. Criteria 1, 4, and 6, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  ARC-links-derived-from-forwarding-tables back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted, where an existing test of the links, of the
  topology in `app`, or of the REST lists has to change an assertion, where the store needs a schema
  version, or where `nuc gate` is still red after three attempts at one cause.
