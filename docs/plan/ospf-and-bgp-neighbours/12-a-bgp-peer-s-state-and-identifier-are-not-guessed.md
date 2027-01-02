# Ticket: A BGP peer's state and identifier are not guessed

<!-- Cut from ticket 04 of docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01, by the
     maintainer's answer 15 to round 1 of the review of the plan: ticket 04's criteria of the
     states and of the identifier's length, so that both parts stay below 400 lines. Ticket 04
     builds both rules; this ticket pins them. Every value here is a documentation value. -->

## What to build

An operator sees each BGP peer's state by the name BGP4-MIB gives it, `other` where the MIB names
none, and an empty router ID where the peer's identifier is not four octets, never a guess. This
implements API-routing-neighbours, clauses 11 and 12, for the BGP reading of ticket 04:

- A test sends each of the six states of BGP4-MIB and a value the MIB does not name through the
  reading of ticket 04 (clause 11).
- A test sends a `bgpPeerIdentifier` of another length than four octets through the same reading
  (clause 12).

Ticket 04 builds both rules, so both tests are pins. The size is about 160 lines with this file's
deletion.

## Acceptance criteria

- [ ] Given each of the six states and a value the MIB does not name, when read, then each is sent
      by its name and the last as `other`. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-routing-neighbours G-12`. A pin: the hand-off names the edit to the reading
      that makes it fail (clause 11).
- [ ] Given a peer identifier of another length than four octets, when read, then it is sent with
      `router_id` empty. A pin, in the same way (clause 12).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/adapter-snmp/tests/`, and `crates/adapter-snmp/src/` only where a pin finds the
  reading of ticket 04 wrong.
- `docs/adr/API-routing-neighbours.md`: clauses 10 to 12, and *Enforcement*.
- RFC 4273 (<https://www.rfc-editor.org/rfc/rfc4273.txt>) for `bgpPeerState` and its labels, and
  `bgpPeerIdentifier`.
- The golden path: ticket 04's BGP reading and its tests; ticket 10's pins of the OSPF reading,
  where they have merged.
- The seam: the reader against the agents of the simulator.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/04-a-router-s-bgp-peers-are-sent.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 and 2, a diff and `nuc gate` the last.
- The scope is two tests of one reading of the adapter. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the store, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a state or a router ID a test finds wrong. The review reads the reading
  against the RFC text, and ticket 08 against a lab router. Each pin is seen to fail under the
  edit its hand-off names.
- Stop: the session writes what it found here and hands off where a pin finds the reading of
  ticket 04 wrong beyond the rule it pins, where an existing test must change, or where
  `nuc gate` is still red after three attempts at one cause.
