# Ticket: A router's BGP peers are sent as routing neighbours

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The third reading of
     API-routing-neighbours. The limits of BGP4-MIB stay limits (decision 4 of the maintainer's
     answers of 2027-01-01). Every value here is a documentation value. -->

## What to build

When Scout queries a router that runs BGP, it records each BGP peer with its address, the local
address of the session, both AS numbers, the peer's identifier, the router's own, and the state.
This implements API-routing-neighbours, clauses 4 to 6, 10 to 12, and 15 for BGP4-MIB:

- The agents of the simulator serve `bgpPeerTable`, `bgpLocalAs`, and `bgpIdentifier`
  (clause 15).
- The reader reads `bgpPeerState` on every device, and `bgpPeerIdentifier`, `bgpPeerLocalAddr`,
  `bgpPeerRemoteAs`, `bgpLocalAs`, and `bgpIdentifier` only where it has a row (clause 10). It
  sends `protocol` `bgp`, `address` from the index, and `interface_index` 0.
- The reader's new step joins its list of steps.
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the BGP peer table and the known
  limits of the readings (decision 10): IPv6 BGP peers, four-octet AS numbers and the failure of
  a value out of its range, routing instances and VRFs, and virtual OSPF neighbours.

The size is about 370 lines with this file's deletion.

## Acceptance criteria

- [ ] Given an agent whose `bgpLocalAs` is 64496 and `bgpIdentifier` 192.0.2.1, and whose
      `bgpPeerTable` lists the peer 198.51.100.2 with the identifier 198.51.100.12, the local
      address 198.51.100.1, and the remote AS 64497 as established(6), when read, then the batch
      holds one complete observation with those values, `protocol` `bgp`, `interface_index` 0, and
      the state `established`. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-routing-neighbours G-12` and is seen to fail before the reading exists
      (clauses 4, 5, 10, 11).
- [ ] Given each of the six states and a value the MIB does not name, when read, then each is sent
      by its name and the last as `other` (clause 11).
- [ ] Given an agent without `bgpPeerTable`, when read, then one complete observation sets
      `protocol` `bgp` alone, and no request reads another column or a scalar (clauses 5, 10).
- [ ] Given an agent that stops answering inside `bgpPeerTable`, when read, then the BGP list is
      incomplete with a `collect.failure/1` of its step that says the target answered, and given a
      cut in `bgpPeerRemoteAs`, no row whose AS was not read is sent (clauses 5, 6).
- [ ] Given a peer identifier of another length than four octets, when read, then it is sent with
      `router_id` empty (clause 12).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/adapter-snmp/src/` (a new reading, `mib.rs`, `simulator.rs`, `lib.rs`),
  `crates/adapter-snmp/tests/`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-routing-neighbours.md`: clauses 4 to 6, 10 to 13, 15, *Consequences*, and
  *Enforcement*.
- RFC 4273 (<https://www.rfc-editor.org/rfc/rfc4273.txt>) for `bgpLocalAs`, `bgpIdentifier`,
  `bgpPeerTable`, its index, and its columns: read each arc and index from the RFC text.
- `docs/backlog/a-value-out-of-its-range-fails-its-step-as-a-timeout-and-is-asked-twice.md`, for
  the known limit of a four-octet AS number.
- The golden path: ticket 01's OSPF reading, its agent, and its tests.
- The seam: the reader against the agents of the simulator.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/01-a-router-s-ospf-neighbours-are-sent.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 5, a diff and `nuc gate` the last.
- The scope is one reading of the adapter and its agent. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the store, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a field a test finds wrong. The review reads the reader against the RFC
  text, and ticket 08 against a lab router. Criterion 1, seen to fail before the reading, proves
  it right.
- Stop: the session writes what it found here and hands off where a clause proves wrong or unclear
  against the RFC text, where an existing test must change, or where `nuc gate` is still red after
  three attempts at one cause.
