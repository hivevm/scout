# Ticket: The spanning tree of a bridge is listed with the state of each port

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The STP states of
     G-11, for the one instance BRIDGE-MIB and RSTP-MIB show (point 8 of the maintainer's answers
     of 2026-12-30). Every value here is a documentation value. -->

## What to build

When Scout queries a bridge, it records its spanning tree, its version, its priority, its root,
its root port, and its cost to the root, and the spanning tree state of each bridge port, and
lists them with the device. This implements clauses 9, 18, 20, 21, 27 to 32, 35, and 36 of the
proposed ADR API-bridge-and-resolution-entries:

- The kind `inventory.spanning-tree/1` stands under `schema/scout/inventory/`, one package of
  its own, with recorded bytes (clauses 4, 20).
- The field `state` of `inventory.bridge-port/1`, which ticket 02 left empty, is set from
  `dot1dStpPortState` (clauses 18, 27). Adding it keeps the kind's version
  ([ARC-protobuf-schemas §6](../../adr/ARC-protobuf-schemas.md)).
- The agents of the simulator serve `dot1dStpPortTable`, the scalars of the group `dot1dStp`, and
  `dot1dStpVersion` of RSTP-MIB (clause 30).
- The reader reads `dot1dStpPortState` on every device, and the group and the version only where
  the port table has a row (clauses 27, 28). The tables of the bridge of clause 9 gain
  `dot1dStpPortTable`. It maps the root port to its interface by the bridge port map.
- `crates/fuzz` gains a target for the port table and one for the group (clause 31).
- The inventory lists with each device its spanning tree in force, and each bridge port with its
  state (clause 32). The device gains the field of the spanning tree.
- `adapter-sqlite` stores the field in the device's stored body (clause 35; *The store* below).
- The REST adapter lists the spanning tree and each port's state with the device (clause 36).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the tables, and the known limits of
  MSTP instances, of PVST+, of port roles, and of RSTP's discarding state.

**The store (point 6 of the maintainer's answers of 2026-12-30).** This ticket touches
`crates/adapter-sqlite/src/`. It follows the one pattern the maintainer approved in advance: the
spanning tree is a new field of the device's stored body, by the next free tag, and the state
reaches the bridge ports as ticket 02 stores them, by a new tag where they have one of their own,
with no new table and no new schema version. A body stored before reads with both empty. **The
fallback:** where either needs a new table, a new schema version, or a step of the migrations,
the pre-approval does not hold. The session then stops before it changes the store, writes what
it found here, and hands off. This ticket and every later ticket that touches the store then run
with the maintainer.

## Acceptance criteria

- [ ] Given an agent whose group `dot1dStp` gives the priority 32768, a designated root of eight
      octets with the priority 4096 and the MAC address `00:00:5e:00:53:01`, the root cost 4, and
      the root port 3, whose version is rstp(2), and whose port table gives ports 1 to 3, when
      read, then the batch holds one complete observation of `inventory.spanning-tree/1` with
      those values, `version` `rapid`, and `root_interface_index` the interface the map gives
      port 3. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-bridge-and-resolution-entries G-11` and is seen to fail before the reading
      exists (clauses 20, 21, 28).
- [ ] Given port states disabled(1) to broken(6) and a value the MIB does not name, when read,
      then each bridge port is sent with its state by its name, the last `other`. Given a port
      that the port table does not list, then its state is empty (clauses 18, 27).
- [ ] Given versions stpCompatible(0), rstp(2), a value the MIB does not name, and none, when
      read, then each is sent `compatible`, `rapid`, `other`, and empty (clause 28).
- [ ] Given a designated root of seven octets, when read, then `root_priority` is 0 and
      `root_mac` empty (clause 28).
- [ ] Given an agent whose forwarding and VLAN tables are empty and whose port table has a row,
      when read, then requests read the bridge port map: a case added to
      `a_map_is_read_only_where_its_forwarding_table_has_a_row` (clause 9).
- [ ] Given an agent with no bridge table, when read, then one complete observation of the
      spanning tree sets nothing, one request reads `dot1dStpPortState`, and no request reads the
      group or the version: prefixes added to the request count test of ticket 01 (clauses 21,
      27, 28).
- [ ] Given an agent that stops answering inside the port table, when read, then the bridge ports
      are incomplete with a failure that says the target answered (clauses 6, 21).
- [ ] Given generated observations of the spanning tree above, when the inventory derives, then
      the device lists it, and each bridge port its state. A later complete list replaces them,
      and an incomplete one only adds (clause 32).
- [ ] Given a device body stored before this ticket, when read, then its spanning tree is empty
      and each stored bridge port's state is empty; a round trip keeps both (clause 35). The device
      of the contract tests, `core_app::contract::device`, gains the field with a value. The two
      tests of `crates/adapter-sqlite/tests/sqlite.rs` that read a body of schema version 1 gain the
      one line that sets it empty, as 2b51ee13 did for the resolved addresses.
- [ ] Given a run over an agent of the simulator that serves the bridge above, when the API lists
      the device, then it lists its spanning tree and port 3's state (clause 36).
- [ ] Given the recorded bytes of `inventory.bridge-port/1` that ticket 02 wrote, when the schema
      test runs after the field `state` is added, then they still decode (clauses 6 and 7
      of ARC-protobuf-schemas).
- [ ] Given the fuzz targets, when the replay test runs, then it replays the seeds of both new
      targets (clause 31, Q-8).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line but the one each new
      case or added prefix needs, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `schema/scout/inventory/`, `schema/recorded/`, `crates/core-model/src/`,
  `crates/core-model/tests/schema.rs`, `crates/adapter-snmp/src/`, `crates/adapter-snmp/tests/`,
  `crates/fuzz/`, `crates/mod-inventory/src/`, `crates/mod-inventory/tests/`,
  `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/tests/sqlite.rs`,
  `crates/core-app/src/contract.rs`, `crates/adapter-rest/src/json.rs`, `crates/app/tests/run.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/API-bridge-and-resolution-entries.md`: clauses 9, 18, 20, 21, 27 to 32, 35, 36, and
  *Enforcement*; `docs/adr/ARC-protobuf-schemas.md` clauses 6 and 7.
- RFC 4188 (<https://www.rfc-editor.org/rfc/rfc4188.txt>) for the group `dot1dStp`,
  `dot1dStpPortTable`, `dot1dStpPortState`, and `BridgeId`; RFC 4318
  (<https://www.rfc-editor.org/rfc/rfc4318.txt>) for `dot1dStpVersion`. Read each arc from the RFC
  text, and what `dot1dStpRootPort` gives on the root itself.
- The dispatcher's report of the walk, by table names, as the session's prompt hands it.
- The glossary: *Spanning tree*, *Bridge port*.
- The golden path: ticket 02's bridge ports, through the same layers.
- The seams: those of ticket 01.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/02-a-trunk-is-listed-with-its-native-vlan.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 12, a diff and `nuc gate` the last.
- The scope is two readings of one adapter, their agents and fuzz targets, one kind and one field
  of another, one field of the device through the inventory, the store, and the API. A wrong
  result costs one revert.
- It changes no ADR and not the specification, and touches no credential code (clauses 1 and 11
  of DEV-agent-harness-of-three). It changes the store only by the pattern the maintainer
  approved in advance, point 6; its fallback stops the session. One open ticket, worked in
  sequence on the spec's `feat/` branch.
- A wrong result shows as a wrong state, version, or root in the tests, or a body that does not
  read back. The review reads the diff. Criteria 1, 2, and 6, seen to fail before the change,
  prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-bridge-and-resolution-entries back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted and the sentence clause 21 gained on
  2026-12-31 by the maintainer's decision, where the RFC text names an object
  differently from the ADR, where the fallback of *The store* applies, where an existing test must
  change beyond the cases and prefixes named above and the line the store criterion names, or where
  `nuc gate` is still red after three attempts at one cause.
