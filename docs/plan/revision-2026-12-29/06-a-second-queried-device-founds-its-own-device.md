# Ticket: A second queried device founds its own device beside a joined endpoint

<!-- Filed on 2026-12-29 by the second design revision of the day, of the feature spec
     endpoints-from-mac-and-arp-tables. A decision: a clause of an accepted ADR that the system
     questions. Made from the backlog entry "A second device known by weak identifiers alone
     joins the same endpoint", which this commit deletes. The maintainer said yes to this ticket
     on 2026-12-29 (NUC-large-work-is-planned §8). -->

## What to build

Clause 8 of
API-endpoints-continued-by-their-device, superseded by API-endpoints-joined-by-one-device,
taken over word for word from the ADR it supersedes, joins a queried device to the endpoint whose
`learned-mac` one of its interfaces lists while that endpoint is known by weak identifiers alone.
A device that answers with no strong or medium identifier leaves the endpoint known by weak
identifiers alone after the join. So a second such device that lists the same MAC address, while
the list that founded the endpoint is in force, joins the same endpoint too: two queried devices
become one device by the `learned-mac` and their addresses alone. `endpoint_for` of
`crates/mod-inventory/src/identity.rs` decides it so.

The pin `a_second_device_known_by_weak_identifiers_alone_joins_the_same_endpoint` of
`crates/mod-inventory/tests/endpoints.rs` shows it: the endpoint of run 1, a device at one address
that lists the MAC address in run 2, and one at another address in run 3, are one device under the
endpoint's identifier. Round 2 of the review of that ADR found it, the dispatcher left it to the
next design revision on 2026-12-28, and the overview names it among the known limits of
`mod-inventory`.

The maintainer decided on 2026-12-29: that join is a merge of two devices by a weak identifier,
which G-5 and clause 8 of
[API-devices-merge-by-identifier-strength](../../adr/API-devices-merge-by-identifier-strength.md)
forbid, and a claim in doubt, which Q-3 forbids. An ADR that supersedes
API-endpoints-continued-by-their-device, now API-endpoints-joined-by-one-device, decides instead
that clause 8 joins only an endpoint that no queried device has joined yet, so the second device
founds its own. This ticket does not write that ADR: its session proposes it through the skill
`propose-adr`.

Clause 11 does not copy the join: it continues only an earlier device known by weak identifiers
alone, and one device once. It can move the identifier instead: where the first device joined by
weak identifiers alone and a second device's sighting is seen before every sighting of the
first, by a clock that runs behind, the second device continues the identifier and the first
gets a new one. The maintainer's decision names clause 8 only; clause 11 stays as it reads.

This ticket is worked with the maintainer in two phases:

1. **The ADR.** The session writes the superseding ADR through the skill `propose-adr`, as
   `proposed`, and hands it to the maintainer. The phase ends with the maintainer's yes, or with
   the maintainer's changes taken in and a yes.
2. **The code.** Once the maintainer accepted the ADR, the session makes `endpoint_for` follow
   it, turns the pin into the test of the new clause 8, and states the rule in the known limits
   of `mod-inventory` in `docs/ARCHITECTURE.md`. The pin's doc still names the backlog entry
   this ticket was made from; it names the new clause instead.

## Acceptance criteria

- [ ] Given the proposal, when the maintainer reads it, then one ADR under `docs/adr/`, written
  through `propose-adr`, supersedes
  API-endpoints-continued-by-their-device, as API-endpoints-joined-by-one-device; its clause 8
  joins only an endpoint that no queried device has joined, and every other clause reads as
  before; `nuc check` passes on it.
- [ ] Given the maintainer's yes, when the record is read, then the new ADR is accepted and
  API-endpoints-continued-by-their-device is superseded by API-endpoints-joined-by-one-device in
  the same change, its citations moved as section 5 of `propose-adr` says; no code changed before
  the yes.
- [ ] Given the endpoint of a MAC address, joined by a queried device known by weak identifiers
  alone, and a second such device at another address that lists the same MAC address while the
  list that founded the endpoint is in force, when the inventory derives, then the second is a
  device of its own, and the first keeps the endpoint's identifier; the test is seen to fail
  before the code changes.
- [ ] Given the tests that cited
  API-endpoints-continued-by-their-device, now API-endpoints-joined-by-one-device, when they run,
  then each passes, citing the new ADR where it decides them; a test that changes has its reason
  in the hand-off.
- [ ] Given `docs/ARCHITECTURE.md`, when the known limits of `mod-inventory` are read, then none
  says that a second queried device joins an endpoint that a first joined.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: a new ADR under `docs/adr/`, the status of
  `docs/adr/API-endpoints-continued-by-their-device.md`, and the index the README of `docs/adr/`
  names; `crates/mod-inventory/src/identity.rs`; `crates/mod-inventory/tests/endpoints.rs`; the
  citations `git grep -n API-endpoints-continued-by-their-device -- crates` lists;
  `docs/ARCHITECTURE.md`, the known limits of `mod-inventory`.
- Read first of all, whole:
  API-endpoints-continued-by-their-device (now API-endpoints-joined-by-one-device), since this
  ticket supersedes it; the skill `propose-adr`; `docs/adr/README.md`, the mechanics of a
  supersession.
- Clauses 8 and 14 of API-devices-merge-by-identifier-strength; G-5 and Q-3 of
  `docs/SPECIFICATION.md`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
- The golden path: `a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart` in
  `crates/mod-inventory/tests/endpoints.rs`, where the first device is known by a strong or
  medium identifier and the second stays apart.
- The seam: the derivation of `mod-inventory`, fed with generated observations by the helpers of
  `crates/mod-inventory/tests/endpoints.rs`.

## Blocked by

- None (can start immediately)

## Mode

with the human. The ticket's session proposes an ADR that supersedes an accepted one, and only
the maintainer decides an ADR (DEV-agent-harness-of-three §1), so NUC-large-work-is-planned §10
does not admit it unattended. The maintainer's yes decides the rule; the tests of criteria 3 and
4 decide the code. Stop: the session hands off after the proposal until the maintainer answers;
it hands off where the maintainer's answer changes a clause beyond clause 8, where the code would
need a clause the accepted ADR does not hold, or where the checks stay red after three attempts
at one cause.
