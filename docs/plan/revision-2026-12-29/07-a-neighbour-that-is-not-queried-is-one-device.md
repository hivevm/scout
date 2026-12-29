# Ticket: A neighbour that is not queried is one device, not an endpoint and a placeholder

<!-- Filed on 2026-12-29 by the second design revision of the day, of the feature spec
     endpoints-from-mac-and-arp-tables. A decision: one device shown twice, which ticket 11 of
     that spec found in the recordings. Made from the backlog entry "A neighbour that is not
     queried is both an endpoint and a placeholder", which this commit deletes. The maintainer
     said yes to this ticket on 2026-12-29 (NUC-large-work-is-planned §8). Every value here is a
     documentation value or one of the recordings. -->

## What to build

The Zyxel GS1915-26HPv2 reports one neighbour by LLDP at its port 23, by the neighbour's chassis
MAC address, and its forwarding table holds that MAC address as learned at the same port. The
neighbour is not queried. From the recordings, the inventory founds an endpoint of that MAC
address, known by its `learned-mac`, and the topology ends the one-sided link of the report at a
placeholder of its `chassis-id`. So one device shows twice: as an endpoint without a link, since
port 23 is an uplink, and as the placeholder at the link. A report finds a device by the
identifiers that device holds, and the endpoint holds the MAC address as a `learned-mac`, not as
a `chassis-id`; so no rule joins the two.

The pins `recorded_zyxel_forwarding_table_gives_its_endpoints` of
`crates/mod-inventory/tests/endpoints.rs` and of `crates/mod-topology/tests/forwarding.rs`, and
`r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link` of
`crates/mod-topology/tests/links.rs`, show it. The overview names it among the known limits of
`mod-inventory`.

The two readings the backlog entry left open:

- a report whose chassis ID is the `learned-mac` of exactly one endpoint ends its link at that
  endpoint, and founds no placeholder;
- the two stay apart, and an ADR says why an endpoint and a placeholder of one MAC address are no
  double.

The maintainer decided on 2026-12-29 that this is a ticket of its own, after ticket 06 of this
directory: it changes the lookup of a neighbour in `mod-topology` (`far` in
`crates/mod-topology/src/lib.rs`), and it reads clause 22 of
API-devices-merge-by-identifier-strength, superseded by API-neighbours-end-at-their-endpoint,
by which a report of a neighbour that no device holds finds its placeholder. Clauses 4 and 5 of
API-endpoints-joined-by-one-device, which ticket 06 made supersede its predecessor, decide
the endpoint. Either reading changes or adds a clause of an accepted ADR, so this ticket does not
write that ADR: its session proposes it through the skill `propose-adr`, with the first reading as
its decision and the second among its alternatives.

This ticket is worked with the maintainer in two phases:

1. **The ADR.** The session writes the ADR through the skill `propose-adr`, as `proposed`,
   superseding each accepted ADR whose clause it changes, and hands it to the maintainer. The
   phase ends with the maintainer's yes, or with the maintainer's changes taken in and a yes.
2. **The code.** Once the maintainer accepted the ADR, the session makes the lookup of a
   neighbour follow it, and the pins and the overview state what the recordings then give. Where
   the maintainer takes the second reading, the ticket ends with the ADR, and the overview names
   the case as decided, not as a limit.

## Acceptance criteria

- [ ] Given the proposal, when the maintainer reads it, then one ADR under `docs/adr/`, written
  through `propose-adr`, decides whether a report whose chassis ID is the `learned-mac` of exactly
  one endpoint ends its link at that endpoint, names the other reading among its alternatives, and
  supersedes each accepted ADR whose clause it changes; `nuc check` passes on it.
- [ ] Given the maintainer's yes, when the record is read, then the new ADR is accepted and each
  ADR it supersedes is superseded by it in the same change, its citations moved as section 5 of
  `propose-adr` says; no code changed before the yes.
- [ ] Given the first reading taken, a switch that reports a neighbour by LLDP at a port by its
  chassis MAC address, no run that queries the neighbour, and the switch's entry of that MAC
  address learned at the same port, when the inventory and the topology derive, then the report's
  link ends at the endpoint of that MAC address, and no placeholder holds it; the test is seen to
  fail before the code changes.
- [ ] Given the recordings of the Zyxel, when the pins named above run, then each asserts what
  the accepted ADR decides for the neighbour at port 23; a pin that changes has its reason in the
  hand-off.
- [ ] Given `docs/ARCHITECTURE.md`, when the known limits of `mod-inventory` are read, then none
  says that no rule joins the endpoint and the placeholder of one neighbour.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: a new ADR under `docs/adr/`, the status of each ADR it supersedes, and the index the
  README of `docs/adr/` names; `crates/mod-topology/src/lib.rs`; `crates/mod-topology/tests/`
  (`links.rs`, `forwarding.rs`); `crates/mod-inventory/tests/endpoints.rs`;
  `docs/ARCHITECTURE.md`, the known limits of `mod-inventory`.
- Read first of all: the skill `propose-adr`; clause 22 of
  API-devices-merge-by-identifier-strength, now API-neighbours-end-at-their-endpoint; clauses 4
  and 5 of the ADR that decides the endpoint once ticket 06 has closed;
  `docs/adr/README.md`, the mechanics of a supersession.
- ARC-forwarding-links-only-beyond-doubt, on the port of a neighbour report; G-5 of
  `docs/SPECIFICATION.md`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
- `docs/CONVENTIONS.md`: "A test of a recording pins what its rule decides, not what the file
  happens to hold".
- The golden path, in `crates/mod-topology/tests/links.rs`:
  `r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link`.
- The seam: the derivation of `mod-topology`, fed with generated observations and devices by the
  helpers of `crates/mod-topology/tests/links.rs`.

## Blocked by

- docs/plan/revision-2026-12-29/06-a-second-queried-device-founds-its-own-device.md

## Mode

with the human. The ticket's session proposes an ADR that changes or adds a clause of an accepted
one, and only the maintainer decides an ADR (DEV-agent-harness-of-three §1), so
NUC-large-work-is-planned §10 does not admit it unattended. The maintainer's yes decides the
reading; the tests of criteria 3 and 4 decide the code. Ticket 06 supersedes the ADR whose
clauses 4 and 5 this ticket reads, so it comes first. Stop: the session hands off after the
proposal until the maintainer answers; it hands off where a recording has to change, where the
code would need a clause the accepted ADR does not hold, or where the checks stay red after three
attempts at one cause.
