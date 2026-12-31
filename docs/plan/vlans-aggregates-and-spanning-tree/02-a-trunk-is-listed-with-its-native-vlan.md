# Ticket: Each bridge port is listed with its VLANs, and a trunk with its native VLAN

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The trunks of
     G-11, as point 2 of the maintainer's answers of 2026-12-30 defines them. Every value here is
     a documentation value. -->

## What to build

When Scout queries a switch, it records each bridge port with its interface, its tagged and
untagged VLANs, and its native VLAN, and lists them with the device. A port that is a tagged
member of at least one VLAN is listed as a trunk. This implements clauses 18, 21, 23, 24, 30 to
33, 35, and 36 of the proposed ADR API-bridge-and-resolution-entries:

- The kind `inventory.bridge-port/1` stands under `schema/scout/inventory/`, one package of its
  own, with recorded bytes (clauses 4, 18). Its field `state` stays empty until ticket 04.
- The agents of the simulator serve the egress and untagged columns of both VLAN tables and
  `dot1qPortVlanTable` with `dot1qPvid` (clause 30).
- The reader takes each VLAN's member ports from the current table, else from the static table,
  by the bit order of the MIB, and each port's PVID from `dot1qPortVlanTable`, read where a table
  of the bridge has a row (clauses 23, 24). It sends one observation per bridge port that the map,
  the port lists, or the PVID table name, mapped to its interface by the map (clause 21).
- `crates/fuzz` gains a target for the reading of the port lists and the PVIDs (clause 31).
- One function of `core-model` decides whether a bridge port is a trunk, by the rule of clause 33.
- The inventory lists with each device its bridge ports in force, each with whether it is a
  trunk (clause 32). The device gains the field.
- `adapter-sqlite` stores the field in the device's stored body (clause 35; *The store* below).
- The REST adapter lists the bridge ports with the device, each with its trunk and native VLAN
  (clause 36).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the new columns and table.

**The store (point 6 of the maintainer's answers of 2026-12-30).** This ticket touches
`crates/adapter-sqlite/src/`. It follows the one pattern the maintainer approved in advance: the
bridge ports are a new field of the device's stored body, by the next free tag, with no new table
and no new schema version. A body stored before reads with the field empty. **The fallback:**
where the field needs a new table, a new schema version, or a step of the migrations, the
pre-approval does not hold. The session then stops before it changes the store, writes what it
found here, and hands off. This ticket and every later ticket that touches the store then run
with the maintainer.

**The failures of a cut (approved by the maintainer, point 25 of the decisions of 2026-12-31).** A
cut of a VLAN table or of the bridge port map leaves the bridge ports incomplete too, so its batch
gains the failure of their step (clauses 6 and 21). Eight tests of `crates/adapter-snmp/tests/`
assert every failure of such a batch. In each of them this ticket adds the failure of the bridge
ports' step to the failures the test expects, and changes nothing else of it:

- in `forwarding.rs`: `a_map_of_the_bridge_ports_cut_off_makes_every_entry_incomplete` and
  `a_vlan_map_cut_off_makes_every_entry_incomplete`;
- in `vlans.rs`:
  `a_static_vlan_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered`,
  `a_current_vlan_table_cut_off_makes_the_vlans_incomplete_with_a_failure_of_each_list`,
  `a_vlan_the_cut_status_column_did_not_reach_is_not_sent_inactive`,
  `a_row_of_the_current_table_whose_status_was_not_read_is_not_sent_other`,
  `a_vlan_the_cut_static_table_did_not_reach_is_not_sent_without_its_name`, and
  `a_current_vlan_table_cut_off_beside_bridge_mib_alone_is_a_failure_of_the_vlans`.

## Acceptance criteria

- [ ] Given an agent whose current table gives VLAN 10 the egress ports 1 to 4 and the untagged
      ports 1 to 4, VLAN 20 the egress port 4 and no untagged port, and whose PVID table gives
      ports 1 to 3 PVID 10 and port 4 PVID 10, when read, then the batch holds one complete
      observation of `inventory.bridge-port/1` per port: ports 1 to 3 untagged in 10, port 4
      tagged in 20 and untagged in 10, each with its native VLAN 10 and the interface the map
      gives it. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-bridge-and-resolution-entries G-11` and is seen to fail before the reading
      exists (clauses 18, 21, 23, 24).
- [ ] Given a port list whose first octet is `0x80`, when read, then bridge port 1 is its one
      member. Given a port list of nine octets with the last bit set, then bridge port 72 is its
      one member (clause 23).
- [ ] Given an agent whose current table gives no egress list for VLAN 30 and whose static table
      gives it the egress port 2 and no untagged port, when read, then port 2 is a tagged member
      of 30 (clause 23).
- [ ] Given a port that a port list names and the map does not, when read, then it is sent with
      its number and `interface_index` 0 (clauses 9, 21).
- [ ] Given an agent with no bridge table, when read, then one complete observation of the kind
      sets nothing, and no request reads `dot1qPortVlanTable`: a prefix added to the request
      count test of ticket 01 (clauses 21, 24).
- [ ] Given an agent that stops answering inside `dot1qPortVlanTable`, when read, then the bridge
      ports are incomplete with a failure that says the target answered (clauses 6, 21).
- [ ] Given an agent that stops answering inside `dot1qPortVlanTable` or the bridge port map,
      when read, then only the ports whose row of that table was read are sent. Given an agent
      that stops answering inside a port list column of a VLAN table, when read, then no bridge
      port is sent, and the list is incomplete with a failure (clause 21).
- [ ] Given a bridge port tagged in VLAN 20, when the model's function decides, then it is a
      trunk with the native VLAN of its PVID. Given a port untagged in VLAN 10 alone, then it is
      none (clause 33).
- [ ] Given generated observations of a switch with the bridge ports above, when the inventory
      derives, then the device lists them, port 4 as a trunk with native VLAN 10. A later complete
      list replaces them, and an incomplete one only adds (clause 32).
- [ ] Given a device body stored before this ticket, when read, then its bridge ports are empty,
      and a round trip keeps them (clause 35). The device of the contract tests,
      `core_app::contract::device`, gains the field with a value. The two tests of
      `crates/adapter-sqlite/tests/sqlite.rs` that read a body of schema version 1 gain the one line
      that sets it empty, as 2b51ee13 did for the resolved addresses.
- [ ] Given a run over an agent of the simulator that serves the switch above, when the API lists
      it, then it lists port 4 as a trunk with its tagged VLAN 20 and native VLAN 10 (clause 36).
- [ ] Given the fuzz targets, when the replay test runs, then it replays the seeds of the new
      target (clause 31, Q-8).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line but the one each added
      prefix of the request count test needs and the lines that assert the failures in the
      eight tests of *The failures of a cut*, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`.

## Read first

- Touches: `schema/scout/inventory/`, `schema/recorded/`, `crates/core-model/src/`,
  `crates/core-model/tests/schema.rs`, `crates/adapter-snmp/src/`, `crates/adapter-snmp/tests/`,
  `crates/fuzz/`, `crates/mod-inventory/src/`, `crates/mod-inventory/tests/`,
  `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/tests/sqlite.rs`,
  `crates/core-app/src/contract.rs`, `crates/adapter-rest/src/json.rs`, `crates/app/tests/run.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/API-bridge-and-resolution-entries.md`: clauses 9, 18, 21, 23, 24, 30 to 33, 35, 36,
  and *Enforcement*.
- RFC 4363 (<https://www.rfc-editor.org/rfc/rfc4363.txt>) for the egress and untagged columns of
  both VLAN tables, `dot1qPortVlanTable`, `dot1qPvid`, and the `PortList` bit order of its
  section 3.4.2.
- The glossary: *Bridge port*, *Trunk*, *Native VLAN*.
- The golden path: ticket 01's VLANs, through the same layers.
- The seams: those of ticket 01.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/01-the-vlans-of-a-device-are-listed.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 12, a diff and `nuc gate` the last.
- The scope is one reading of one adapter, its agents and fuzz target, one kind, one field of the
  device through the inventory, the store, and the API. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code (clauses 1 and 11
  of DEV-agent-harness-of-three). It changes the store only by the pattern the maintainer
  approved in advance, point 6; its fallback stops the session. One open ticket, worked in
  sequence on the spec's `feat/` branch.
- A wrong result shows as a wrong member, PVID, or trunk in the tests, or as a body that does not
  read back. The review reads the diff. Criteria 1, 2, and 8, seen to fail before the change,
  prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-bridge-and-resolution-entries back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted and the sentence clause 21 gained on
  2026-12-31 by the maintainer's decision, where the RFC text names an object
  differently from the ADR, where the fallback of *The store* applies, where an existing test must
  change beyond the cases and prefixes named above, the eight tests of *The failures of a cut*, and
  the line the store criterion names, or where
  `nuc gate` is still red after three attempts at one cause.
