# Ticket: An OSPF neighbour's local interface is sent, and no state or row is guessed

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The rule of clause 7 that
     ticket 01 leaves out: the local interface, by the index or by the prefix. It pins the state no
     MIB names, the row cut in a later column, and the router ID of another length, which ticket
     01 builds. Every value here is a documentation value. -->

## What to build

An operator sees on which interface each OSPF adjacency of a router runs, where the router's
tables tell it, and 0, never a guess, where they do not. This implements API-routing-neighbours,
clauses 6, 7, 8, 11, and 12 for the OSPF reading of ticket 01:

- An addressless neighbour, whose index `ospfNbrAddressLessIndex` is not zero, takes
  `interface_index` from it (clause 7).
- A numbered neighbour takes the one interface whose address of the same query holds the
  neighbour's address within its prefix. Where none or more than one does, or where the addresses
  of the query are not a complete list, it takes 0. A prefix of length 0 holds none (clause 8).
- Ticket 01 builds three rules, and this ticket adds their tests as pins: a state the MIB does
  not name is sent as `other` (clause 11), a row that a cut in `ospfNbrRtrId` did not reach is not
  sent (clause 6), and a router ID of another length than four octets is sent empty (clause 12).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the rule of the prefix and its known
  limit.

The size is about 300 lines with this file's deletion.

## Acceptance criteria

- [ ] Given an agent whose interface 2 holds 192.0.2.1/24 and whose `ospfNbrTable` lists the
      numbered neighbour 192.0.2.2, when read, then the neighbour is sent with `interface_index`
      2. A test in `crates/adapter-snmp/tests/` cites `Verifies: API-routing-neighbours G-12` and
      is seen to fail before the rule exists (clause 8).
- [ ] Given the same neighbour where no interface's prefix holds it, where two interfaces' prefixes
      hold it, where the one address that would hold it has the prefix length 0, or where the
      address table is cut off, when read, then it is sent with `interface_index` 0 (clause 8).
- [ ] Given a neighbour whose `ospfNbrAddressLessIndex` is 5, when read, then it is sent with
      `interface_index` 5 (clause 7).
- [ ] Given each of the eight states and a value the MIB does not name, when read, then each
      is sent by its name and the last as `other`. A pin: the hand-off names the edit to the
      reading that makes it fail (clause 11).
- [ ] Given an agent that stops answering inside `ospfNbrRtrId`, when read, then no row whose
      router ID was not read is sent, and the list is incomplete. A pin, in the same way
      (clause 6).
- [ ] Given a neighbour whose `ospfNbrRtrId` is not four octets, when read, then it is sent
      with `router_id` empty. A pin, in the same way (clause 12).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/adapter-snmp/src/` (the reading of ticket 01, and where the addresses of a query
  are read), `crates/adapter-snmp/tests/`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-routing-neighbours.md`: clauses 6 to 8, 11, 12, and *Enforcement*.
- RFC 4750 (<https://www.rfc-editor.org/rfc/rfc4750.txt>), `ospfNbrAddressLessIndex`.
- The golden path: the reader's one place that decides which rows of a cut table it read; the map
  of a bridge port to its interface, a value of one table resolved by another of the same query.
- The seam: the reader against the agents of the simulator.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/01-a-router-s-ospf-neighbours-are-sent.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 6, a diff and `nuc gate` the last.
- The scope is one reading of the adapter. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the store, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as an interface a test finds wrong. The review reads the rule against the
  clause, and ticket 08 against a lab router. Criterion 1, seen to fail before the rule, proves it
  right.
- Stop: the session writes what it found here and hands off where the reader cannot see the
  addresses of the same query where it reads the OSPF table, where an existing test must change,
  or where `nuc gate` is still red after three attempts at one cause.
