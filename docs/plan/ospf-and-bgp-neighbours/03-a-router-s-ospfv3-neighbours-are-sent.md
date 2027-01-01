# Ticket: A router's OSPFv3 neighbours are sent as routing neighbours

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The second reading of
     API-routing-neighbours, after the tracer bullet. Every value here is a documentation value. -->

## What to build

When Scout queries a router that runs OSPFv3, it records each OSPFv3 neighbour with its local
interface, its router ID, its address, and its state, and the device lists them by ticket 02's
listing. This implements API-routing-neighbours, clauses 4 to 6, 9, 11, 12, and 15 for OSPFV3-MIB:

- The agents of the simulator serve `ospfv3NbrTable` and `ospfv3RouterId` (clause 15).
- The reader reads `ospfv3NbrState` on every device, and `ospfv3NbrAddress` and `ospfv3RouterId`
  only where it has a row (clause 9). It sends `protocol` `ospfv3`, `interface_index` and
  `router_id` from the index, and each router ID as four octets, most significant first. It drops
  the zone of a zoned address (clause 12). It sends the state by ticket 01's map of states, whose
  `other` ticket 10 pins, so no test of this ticket repeats `other` (clause 11).
- The reader's new step joins its list of steps.
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the OSPFv3 neighbour table.

The size is about 370 lines with this file's deletion, where its tests share the helpers of
ticket 01's tests.

## Acceptance criteria

- [ ] Given an agent whose `ospfv3RouterId` is 3221225985 and whose `ospfv3NbrTable` lists, on the
      interface 3, the neighbour of router ID 3221225986 at fe80::2 as full(8), when read, then the
      batch holds one complete observation with `protocol` `ospfv3`, `interface_index` 3,
      `router_id` 192.0.2.2, `local_router_id` 192.0.2.1, `address` fe80::2, and the state `full`.
      A test in `crates/adapter-snmp/tests/` cites `Verifies: API-routing-neighbours G-12` and is
      seen to fail before the reading exists (clauses 4, 5, 9, 11).
- [ ] Given an agent without `ospfv3NbrTable`, when read, then one complete observation sets
      `protocol` `ospfv3` alone, and no request reads `ospfv3NbrAddress` or `ospfv3RouterId`
      (clauses 5, 9).
- [ ] Given an agent that stops answering inside `ospfv3NbrTable`, when read, then the OSPFv3 list
      is incomplete with a `collect.failure/1` of its step that says the target answered, and
      given a cut in `ospfv3NbrAddress`, no row whose address was not read is sent (clauses 5, 6).
- [ ] Given a neighbour address of another length than an IPv6 address with or without a zone,
      when read, then it is sent with `address` empty (clause 12).
- [ ] Given a neighbour address of the type IPv6 with a zone, when read, then `address` is
      the address without its zone (clause 12).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/adapter-snmp/src/` (the reading of ticket 01, `mib.rs`, `simulator.rs`,
  `lib.rs`), `crates/adapter-snmp/tests/`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-routing-neighbours.md`: clauses 4 to 6, 9, 11, 12, 15, and *Enforcement*.
- RFC 5643 (<https://www.rfc-editor.org/rfc/rfc5643.txt>) for `ospfv3RouterId`, `ospfv3NbrTable`,
  its index, `ospfv3NbrAddress` and its address type, and `ospfv3NbrState`: read each arc and
  index from the RFC text.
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
