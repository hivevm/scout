# Ticket: The Zyxel's forwarding and resolution tables are recorded

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Point 5 of the
     maintainer's answers: the maintainer records the Zyxel GS1915-26HPv2; this ticket takes the
     recording in. Every value here is a documentation value. -->

## What to build

The recordings of the Zyxel GS1915-26HPv2 gain its forwarding and resolution tables, and the
domain modules are tested against them: endpoints, derived links, and resolved addresses from a
real device.

- The maintainer runs `scout serve` against the Zyxel in their network, by SNMPv2c and by SNMPv3,
  and records each run with `simulator record`. Only the maintainer reaches the device and its
  credentials.
- The session checks each recording for what still looks like real data, by the anonymizer of
  ticket 10 and by eye, before anything is staged, and commits it in place of the existing
  recordings.
- Tests derive the endpoints, derived links, and resolved addresses from the recordings and pin
  what the Zyxel gives: which of Q-BRIDGE-MIB and BRIDGE-MIB it answers, its statuses, and its
  resolution table, if it has one.
- Where the Zyxel's answers show a rule of tickets 01 to 06 or 12 wrong, the session records a
  backlog entry and does not fix it here.
- The entry of `simulator` in `docs/ARCHITECTURE.md` names what the recordings now hold.

## Acceptance criteria

- [ ] Given the two recordings, when `git diff --cached` is read before the commit, then no MAC
      address, address, name, serial number, or engine ID of the real device stands in them, and
      `nuc gate`'s secret scan passes.
- [ ] Given each recording, when it is derived through the inventory and the topology, then the
      endpoints, derived links, and resolved addresses it gives are pinned by name in
      `recorded_zyxel_forwarding_table_gives_its_endpoints` of
      `crates/mod-topology/tests/forwarding.rs` and its twin in
      `crates/mod-inventory/tests/endpoints.rs`.
- [ ] Given the existing tests of the recordings, when they run on the new recordings, then they
      pass unchanged; where one would have to change, the session stops.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md`
      shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/simulator/recorded/`, `crates/mod-topology/tests/forwarding.rs`,
  `crates/mod-inventory/tests/endpoints.rs`, `docs/ARCHITECTURE.md`.
- `docs/SPECIFICATION.md`, *Constraints*, *Provenance*;
  `docs/adr/SEC-secret-scan-as-declared-check.md`.
- The module doc of `crates/simulator/src/recording.rs`.
- The golden path: the tests that derive from the recordings today, such as
  `r1_the_recorded_device_without_components_is_known_by_its_engine_id`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/09-the-simulated-network-serves-the-tables.md
- docs/plan/endpoints-from-mac-and-arp-tables/10-a-recording-anonymizes-the-entries.md
- docs/plan/triage-2026-12-28/09-a-recording-makes-up-values-in-the-class-its-readers-ask.md

## Mode

with the human. Only the maintainer reaches the Zyxel and holds its credentials, so only the
maintainer makes the recording (point 5). A recording of a real device enters the repository only
with every value made up that could name it (*Provenance*), and a value missed is compromised once
committed, so the maintainer reads the staged diff before the commit. The session starts once the
maintainer hands it the two recordings under `.scratch/`; it does not run `scout serve` against a
real device. Stop: the session hands off where a recording still holds a real value after the
anonymizer, where an existing test of the recordings has to change, or where `nuc gate` is still
red after three attempts at one cause.

By the maintainer's instruction of 2026-12-29, four existing
tests of the recordings change under this ticket, and no other:

- `the_recording_holds_nothing_that_looks_like_real_data` (`crates/simulator/tests/recording.rs`):
  the counts of `RECORDINGS` become 60 each.
- `r1_the_recorded_device_without_components_is_known_by_its_engine_id` and
  `r1_the_recording_by_v3_gives_the_result_of_v2c_with_vendor_and_model`
  (`crates/mod-inventory/tests/identity.rs`): a helper picks the switch among the derived devices
  by its identifier `lab/engine-id=…`; every assertion stays but `vendor == "890"`, since the
  recording by v2c now names its vendor. The rule stays pinned by
  `an_identifier_with_one_leading_dot_…`, and the devices learned per MAC are pinned in the new
  test of the second criterion.
- `r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link`
  (`crates/mod-topology/tests/links.rs`): the pin of the second made-up IPv4 address goes, and the
  test asserts that the neighbour's link-local address is not among the placeholder's
  identifiers.
