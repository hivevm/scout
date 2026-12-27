# Ticket: A recording anonymizes forwarding and resolution entries

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Point 5 of the
     maintainer's answers: a ticket anonymizes the recording the maintainer makes. Every value
     here is a documentation value. -->

## What to build

`simulator record` writes a recording that holds `topology.forwarding/1` and `net.resolution/1`
observations, with every MAC address and IP address in them made up the same way as in the other
kinds, and refuses what still looks like real data. Today it fails on a kind it does not know.

- The anonymizer of the recording knows both kinds: it makes up the MAC address of each entry and
  the IP address of each resolution entry, the same value by the same made-up one throughout the
  recording, so that an entry's MAC address still matches the interface or the endpoint it names.
- The bridge port, the interface index, the VLAN, the status, and the type stay as the device
  gave them, as the specification's *Provenance* lets the shape of an answer stay.
- Its check of what still looks like real data reads both kinds.
- The module doc of the recording and the entry of `simulator` in `docs/ARCHITECTURE.md` list the
  new values.

## Acceptance criteria

- [ ] Given a database with a forwarding entry whose MAC address is also an interface's MAC address
      of the recorded device, and a resolution entry of that MAC address, when the recording is
      written, then the three hold the same made-up MAC address, and the resolution entry a made-up
      address of RFC 5737: `a_recording_makes_up_the_addresses_of_forwarding_and_resolution_entries`
      of `crates/simulator/tests/recording.rs`.
- [ ] Given the recording, when it is read back and derived through the inventory and the topology,
      then they give the same endpoints and derived links as the database before it, up to the
      made-up values: `a_recording_of_entries_derives_the_same_endpoints`.
- [ ] Given a recording whose entry holds a MAC address the anonymizer did not make up, when it is
      checked, then it is refused: `a_recording_that_still_holds_a_real_mac_address_is_refused`.
- [ ] Given each new test, the line above it cites what the existing tests of `recording.rs` cite.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/
      crates/simulator/recorded/` shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `crates/simulator/tests/recording.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*;
  `docs/adr/SEC-secret-scan-as-declared-check.md`
  on recorded device data.
- `docs/adr/API-forwarding-and-resolution-entries.md` clauses 1, 2.
- The golden path: how `anonymize` makes up the MAC addresses of interfaces and the addresses of
  IP-MIB, and its tests.
- The seam: the recording's functions through `recording.rs`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/03-an-endpoint-at-an-access-port-is-a-derived-link.md
- docs/plan/endpoints-from-mac-and-arp-tables/06-the-reader-reads-the-resolution-table.md
- docs/plan/endpoints-from-mac-and-arp-tables/12-a-device-lists-its-resolved-addresses.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 4, a search and `nuc gate` the last.
- The scope is the anonymizer of one module of the simulator. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code; it commits no
  recording (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a made-up value that no longer matches its interface, or a real-looking
  value let through, which criteria 1 and 3 catch. Both, seen to fail before the change, prove it
  right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-forwarding-and-resolution-entries back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted, where a value of the new kinds cannot be made
  up without changing the shape the specification lets stay, or where `nuc gate` is still red after
  three attempts at one cause.
