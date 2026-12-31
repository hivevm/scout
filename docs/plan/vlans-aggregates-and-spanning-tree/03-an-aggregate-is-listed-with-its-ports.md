# Ticket: Each aggregate is listed with its member ports and their partner

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The aggregates of
     G-11, from IEEE8023-LAG-MIB, else the stack table of IF-MIB (point 5 of the maintainer's
     answers of 2026-12-30). Every value here is a documentation value. -->

## What to build

When Scout queries a device, it records which of its ports are attached to an aggregate and the
partner system each names, and lists each aggregate with the device. This implements clauses 19,
21, 25, 26, 29 to 32, 35, and 36 of the proposed ADR API-bridge-and-resolution-entries:

- The kind `inventory.aggregate-port/1` stands under `schema/scout/inventory/`, one package of
  its own, with recorded bytes (clauses 4, 19).
- The agents of the simulator serve `dot3adAggPortTable` of IEEE8023-LAG-MIB with
  `dot3adAggPortAttachedAggID` and `dot3adAggPortPartnerOperSystemID`, and `ifStackTable` of
  IF-MIB (clause 30).
- The reader reads the aggregate port table on every device, its first column first. Where it
  has no row and the device lists an interface of IANA type 161, it reads the stack table
  (clauses 25, 26). It sends one observation per row (clause 21).
- `crates/fuzz` gains a target for each of the two readings (clause 31).
- The inventory lists with each device its aggregates, each by the aggregate's interface index
  with its member ports and their partner systems (clause 32). The device gains the field.
- `adapter-sqlite` stores the field in the device's stored body (clause 35; *The store* below).
- The REST adapter lists the aggregates with the device (clause 36).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the two tables, and the known limit
  of a static aggregate that only a vendor's table shows.

Where the walk of the spec showed the aggregate in neither table, and the maintainer changed the
source of aggregates, this ticket follows the revised ADR, not the text above.

**The store (point 6 of the maintainer's answers of 2026-12-30).** This ticket touches
`crates/adapter-sqlite/src/`. It follows the one pattern the maintainer approved in advance: the
aggregates are a new field of the device's stored body, by the next free tag, with no new table
and no new schema version. A body stored before reads with the field empty. **The fallback:**
where the field needs a new table, a new schema version, or a step of the migrations, the
pre-approval does not hold. The session then stops before it changes the store, writes what it
found here, and hands off. This ticket and every later ticket that touches the store then run
with the maintainer.

## Acceptance criteria

- [ ] Given an agent whose aggregate port table gives interfaces 1 and 2 the aggregate 100 and
      the partner system `00:00:5e:00:53:01`, and interface 3 the aggregate 0, when read, then
      the batch holds one complete observation of `inventory.aggregate-port/1` per row, each with
      its aggregate and partner. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-bridge-and-resolution-entries G-11` and is seen to fail before the reading
      exists (clauses 19, 21, 25).
- [ ] Given a partner system of five bytes, or of six zero bytes, when read, then it is sent
      empty (clause 25).
- [ ] Given an agent with no aggregate port table, an interface 100 of type 161, and a stack
      table whose rows stack interfaces 1 and 2 under 100 and interface 100 over 0, when read,
      then interfaces 1 and 2 are sent with the aggregate 100 and no partner, and the row of
      lower interface 0 names no port (clause 26).
- [ ] Given an agent with no aggregate port table and no interface of type 161, when read, then
      no request reads the stack table. Given an agent with an aggregate port table of one row,
      then no request reads the stack table either (clause 26).
- [ ] Given an agent with neither table, when read, then one complete observation of the kind
      sets nothing, and one request reads `dot3adAggPortAttachedAggID`: prefixes added to the
      request count test of ticket 01 (clauses 21, 25, 26).
- [ ] Given an agent that stops answering inside the aggregate port table, when read, then the
      list is incomplete with a failure that says the target answered (clauses 6, 21).
- [ ] Given generated observations of the three rows of criterion 1, when the inventory derives,
      then the device lists one aggregate 100 of the ports 1 and 2 with their partner system, and
      port 3 in none. A later complete list replaces them, and an incomplete one only adds
      (clause 32).
- [ ] Given a device body stored before this ticket, when read, then its aggregates are empty,
      and a round trip keeps them (clause 35). The device of the contract tests,
      `core_app::contract::device`, gains the field with a value. The two tests of
      `crates/adapter-sqlite/tests/sqlite.rs` that read a body of schema version 1 gain the one line
      that sets it empty, as 2b51ee13 did for the resolved addresses.
- [ ] Given a run over an agent of the simulator that serves the table of criterion 1, when the
      API lists the device, then it lists the aggregate 100 with its two ports (clause 36).
- [ ] Given the IANA registry of interface types, when the session reads it, then the type the
      reader compares with is `ieee8023adLag`'s number there, named in the hand-off.
- [ ] Given the fuzz targets, when the replay test runs, then it replays the seeds of both new
      targets (clause 31, Q-8).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line but the one each added
      prefix of the request count test needs, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `schema/scout/inventory/`, `schema/recorded/`, `crates/core-model/src/`,
  `crates/core-model/tests/schema.rs`, `crates/adapter-snmp/src/`, `crates/adapter-snmp/tests/`,
  `crates/fuzz/`, `crates/mod-inventory/src/`, `crates/mod-inventory/tests/`,
  `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/tests/sqlite.rs`,
  `crates/core-app/src/contract.rs`, `crates/adapter-rest/src/json.rs`, `crates/app/tests/run.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/API-bridge-and-resolution-entries.md`: clauses 19, 21, 25, 26, 29 to 32, 35, 36, and
  *Enforcement*.
- IEEE8023-LAG-MIB, from the mirror the ADR's *Sources* names, for `dot3adAggPortTable` and its
  columns; RFC 2863 (<https://www.rfc-editor.org/rfc/rfc2863.txt>) for `ifStackTable` and
  `ifStackStatus`; the IANA registry of interface types
  (<https://www.iana.org/assignments/ianaiftype-mib>) for `ieee8023adLag`.
- The dispatcher's report of the walk, by table names, as the session's prompt hands it.
- The glossary: *Aggregate*, *Trunk* (which an aggregate is not).
- The golden path: ticket 01's VLANs, through the same layers; the interface reading of the
  adapter, whose types the stack table's gate reads.
- The seams: those of ticket 01.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/01-the-vlans-of-a-device-are-listed.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 9 and 11, the registry and the hand-off criterion 10, a diff and
  `nuc gate` the last.
- The scope is two readings of one adapter, their agents and fuzz targets, one kind, one field of
  the device through the inventory, the store, and the API. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code (clauses 1 and 11
  of DEV-agent-harness-of-three). It changes the store only by the pattern the maintainer
  approved in advance, point 6; its fallback stops the session. One open ticket, worked in
  sequence on the spec's `feat/` branch.
- A wrong result shows as a wrong aggregate, partner, or a stack table read where it must not be,
  in the tests. The review reads the diff. Criteria 1, 3, and 4, seen to fail before the change,
  prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-bridge-and-resolution-entries back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted and the sentence clause 21 gained on
  2026-12-31 by the maintainer's decision, where the walk showed the aggregate in
  neither table and the maintainer has not decided, where the MIB text or the registry names an
  object differently from the ADR, where the fallback of *The store* applies, where an existing test
  must change beyond the cases and prefixes named above and the line the store criterion names, or
  where `nuc gate` is still red after three attempts at one cause.
