# Ticket: A router's OSPF neighbours are sent as routing neighbours

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The tracer bullet: the first
     slice of API-routing-neighbours through the kind, the reader, and the agents. It waits for
     tickets 03 and 05 of proto-snmp-on-the-async-snmp-release (decision 12 of the maintainer's
     answers of 2027-01-01). Every value here is a documentation value. -->

## What to build

When Scout queries a router that runs OSPF, the batch of the query holds one observation of the
new kind `routing.neighbor/1` per OSPF neighbour, with its address, its router ID, the router's
own router ID, and its state. A router without OSPF sends one empty complete list. This implements
the proposed ADR API-routing-neighbours, clauses 1 to 5, 7 (without the local interface), 13, 15,
and 21, through the kind, the reader, and the agents:

- The kind `routing.neighbor/1` stands under `schema/scout/routing/neighbor/v1/`, with recorded
  bytes and its constant in the kinds of the model (clauses 1, 3).
- The agents of the simulator serve `ospfNbrTable` and `ospfRouterId` from what a test gives them
  (clause 15).
- The reader reads `ospfNbrState` on every device, and `ospfNbrRtrId` and `ospfRouterId` only
  where it has a row (clause 7). It sends `protocol` `ospf`, `address` from the index, and the
  state by the MIB's name (clause 11). It sends `interface_index` 0; ticket 10 adds the local
  interface. From the start it decides the rows of a cut table in the reader's one place
  (clause 6), sends a state the MIB does not name as `other` (clause 11), and sends a router ID
  of another length empty (clause 12). Ticket 10 adds the tests of these three as pins.
- The reader's new step joins its list of steps.
- `ADAPTER_NAMES` of the architecture test gains `ospf` and `bgp` (clause 21, decision 9).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the OSPF neighbour table.

From this ticket until ticket 06, `simulator record` refuses every database, since each device
sends an empty list of a kind the anonymizer does not know. No ticket between them records, so it
costs nothing, and ticket 06 is best worked right after ticket 02.

The size is about 580 lines with this file's deletion, past the limit: the kind with its
schema and recorded bytes about 75, the reading with its columns and its step about 115, the
agent and its test about 70, the three tests of the reading about 170, the names of the
architecture test about 35, the overview about 15, and this file 100. It cannot be cut below.
A tracer bullet is the kind, one reading, and its agent proven together, and none of the three
is verifiable alone. The fields of clause 7 that need rules of their own are already left to
ticket 10. The session names the diff's size in the doubts of its hand-off
([NUC-large-work-is-planned §3](../../adr/NUC-large-work-is-planned.md)).

## Acceptance criteria

- [ ] Given an agent whose `ospfRouterId` is 192.0.2.1 and whose `ospfNbrTable` lists the
      neighbour 192.0.2.2 with the router ID 192.0.2.12 as full(8) and the neighbour 192.0.2.3
      with 192.0.2.13 as twoWay(4), when read, then the batch holds one complete observation of
      `routing.neighbor/1` per neighbour, each with `protocol` `ospf`, `local_router_id`
      192.0.2.1, and the state `full` or `twoWay`. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-routing-neighbours G-12` and is seen to fail before the reading exists
      (clauses 1, 2, 4, 5, 7, 11).
- [ ] Given an agent without `ospfNbrTable`, when read, then one complete observation sets
      `protocol` `ospf` alone, and no request reads `ospfNbrRtrId` or `ospfRouterId` (clauses 5, 7).
- [ ] Given an agent that stops answering inside `ospfNbrTable`, when read, then the OSPF list is
      incomplete, and a `collect.failure/1` names the step and says the target answered (clause 5).
- [ ] Given the recorded bytes of `routing.neighbor/1`, when the schema test of `core-model` runs,
      then it decodes them (clause 3).
- [ ] Given a line of a core crate that names `ospf` inside a word or `bgp` as a word part, when
      the architecture test's cases of `names` run, then each is found. The cases are seen to fail
      before the names join `ADAPTER_NAMES`, and `the_core_names_no_protocol_or_vendor` passes
      (clause 21).
- [ ] Given `each_step_of_a_failure_stands_in_the_list_of_the_reader`, when it runs, then it
      passes with the new step.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `schema/scout/routing/neighbor/v1/`, `schema/recorded/`,
  `crates/core-model/src/kinds.rs`, `crates/core-model/tests/schema.rs`, `crates/adapter-snmp/src/`
  (a new reading, `mib.rs`, `simulator.rs`, `lib.rs`), `crates/adapter-snmp/tests/`,
  `crates/app/tests/architecture.rs`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-routing-neighbours.md`: *Decision*, clauses 1 to 7, 11, 13, 15, and 21, and
  *Enforcement*.
- `docs/adr/ARC-protobuf-schemas.md` clauses 1, 6, 7; `docs/adr/ARC-ports-and-adapters.md` clause
  10.
- RFC 4750 (<https://www.rfc-editor.org/rfc/rfc4750.txt>) for `ospfRouterId`, `ospfNbrTable`, its
  index, `ospfNbrRtrId`, and `ospfNbrState`: read each arc and index from the RFC text.
- The glossary: *Complete list*, *Device*.
- The golden path: the reading of the spanning tree port table, its agent, and its tests; the
  reader's one place that decides which rows of a cut table it read.
- The seam: the reader against the agents of the simulator, as `crates/adapter-snmp/tests/vlans.rs`
  does.
- A hazard: a name of four letters counts anywhere in a word, so `ospf` is found in any word that
  holds it. Where a name finds a word of the core that names no protocol, the session stops.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/03-the-zyxel-gives-its-lists-after-the-switch.md
  docs/plan/proto-snmp-on-the-async-snmp-release/05-the-adr-is-accepted-and-the-specification-names-the-release.md

## Mode

with the human: it is the tracer bullet of a new ADR. The ADR stays proposed; ticket 07 is its
acceptance. Stop: the session hands off where a clause of the ADR proves wrong or unclear against
the code or the RFC text, where an existing test must change, where the names of decision 9 find a
word of the core that names no protocol, or where `nuc gate` is still red after three attempts at
one cause.
