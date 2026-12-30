# Ticket: The VLANs of a device are listed with it

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The tracer
     bullet: the first slice of API-bridge-and-resolution-entries through the reader, the agents,
     a fuzz target, a new kind, the inventory, the store, and the API. The walk of the real device
     comes before it (the spec, *Implementation decisions*). Every value here is a documentation
     value. -->

## What to build

When Scout queries a switch, it records the switch's VLANs, each with its number, its name, and
its status, and lists them with the device in the inventory and through the API. It does so also
where the switch's forwarding table is empty. This implements the proposed ADR
API-bridge-and-resolution-entries, clauses 9, 10, 17, 21, 22, 29 to 32, and 34 to 36, through
every layer:

- The kind `inventory.vlan/1` stands under `schema/scout/inventory/`, one package of its own,
  with recorded bytes (clauses 4, 17).
- The agents of the simulator serve `dot1qVlanStaticTable` with its name column, and the status
  column of `dot1qVlanCurrentTable`, from what a test gives them (clause 30).
- The reader reads `dot1qVlanStaticName` on every device, the rest of the static table only where
  it has a row, and the VLANs of both tables, each once (clause 22). It sends one observation per
  VLAN, a complete list where both tables were read to their end (clause 21).
- The tables of the bridge of clause 9 gain `dot1qVlanStaticTable`. The bridge port map and
  `dot1qVlanCurrentTable` are read where one of them has a row (clauses 9, 10).
  `dot1dStpPortTable` joins them in ticket 04.
- `crates/fuzz` gains a target for the VLAN reading, with seeds, replayed by the replay test
  (clause 31).
- The inventory lists with each device the VLANs in force of its subjects, as it lists its
  interfaces (clause 32). The device gains the field.
- `adapter-sqlite` stores the field in the device's stored body (clause 35; *The store* below).
- The REST adapter lists the VLANs with the device (clause 36).
- `ADAPTER_NAMES` of the architecture test gains `stp`, `rstp`, `mstp`, `lacp`, and `pagp`
  (clause 34).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the VLAN tables, the fuzz target,
  and the known limits of IEEE8021-Q-BRIDGE-MIB and of a vendor's VLAN tables. The entry of the
  inventory names the device's VLANs.

**The store (point 6 of the maintainer's answers of 2026-12-30).** This ticket touches
`crates/adapter-sqlite/src/`. It follows the one pattern the maintainer approved in advance: the
VLANs are a new field of the device's stored body, by the next free tag, with no new table and no
new schema version. A body stored before reads with the field empty. **The fallback:** where the
field needs a new table, a new schema version, or a step of the migrations, the pre-approval does
not hold. The session then stops before it changes the store, writes what it found here, and
hands off. This ticket and every later ticket that touches the store then run with the
maintainer.

## Acceptance criteria

- [ ] Given an agent whose static VLAN table lists VLAN 10 named `alpha` and VLAN 20 named
      `beta`, and whose current table lists VLAN 10 as permanent(2), VLAN 20 as dynamicGvrp(3),
      and VLAN 30 as other(1), when read, then the batch holds one complete observation of
      `inventory.vlan/1` per VLAN: 10 `alpha` `permanent`, 20 `beta` `dynamic`, and 30 with no
      name `other`. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-bridge-and-resolution-entries G-11` and is seen to fail before the reading
      exists (clauses 17, 21, 22).
- [ ] Given an agent whose static table lists VLAN 40 and whose current table does not, when
      read, then VLAN 40 is sent `inactive`. Given a status value the MIB does not name, then it
      is sent `other` (clause 22).
- [ ] Given an agent with neither VLAN table, when read, then one complete observation of the
      kind sets nothing (clauses 6, 7, 21).
- [ ] Given an agent that stops answering inside the static VLAN table, when read, then the VLANs
      are incomplete and a `collect.failure/1` names the step and says the target answered
      (clauses 6, 21).
- [ ] Given an agent with empty forwarding tables and a static VLAN table with a row, when read,
      then requests read the bridge port map and the current VLAN table. A new case of
      `a_map_is_read_only_where_its_forwarding_table_has_a_row`, beside its existing cases, which
      pass unchanged (clauses 9, 10). The comment of its third block names the tables of clause 9.
- [ ] Given an agent that serves no table, when read, then one request reads
      `dot1qVlanStaticName`, and no request reads the bridge port map, the current VLAN table, or
      another column of the static table. A new test counts them from what the agent sees, and
      `a_device_without_a_table_costs_eight_requests_and_reads_no_map` passes unchanged (clauses
      9, 10, 22). Later tickets add their tables to the new test's lists.
- [ ] Given the recorded bytes of `inventory.vlan/1`, when the schema test of `core-model` runs,
      then it decodes them (clause 4).
- [ ] Given generated observations of a switch with a complete list of VLANs 10 and 20, and then
      a complete list of VLAN 10 alone, when the inventory derives, then the device lists VLAN
      10 alone. Given an incomplete list of VLAN 30 after it, then the device lists 10 and 30. A
      test of `mod-inventory` cites the ADR (clause 32).
- [ ] Given a device body stored before this ticket, when the SQLite adapter reads it, then the
      device's VLANs are empty. Given a device with VLANs, when stored and read back, then they
      are equal (clause 35). The device of the contract tests, `core_app::contract::device`, gains
      the field with a value. The two tests of `crates/adapter-sqlite/tests/sqlite.rs` that read a
      body of schema version 1 gain the one line that sets it empty, as 2b51ee13 did for the
      resolved addresses.
- [ ] Given a run over an agent of the simulator that serves a switch with two VLANs and an empty
      forwarding table, when the API lists the switch, then it lists both VLANs with their names
      and statuses. A test in `crates/app/tests/` cites the ADR and G-16 (clauses 32, 36).
- [ ] Given a line of a core crate that names `stp` as a word part, or `lacp` inside a word, when
      the architecture test's cases of `names` run, then each is found. The cases are seen to
      fail before the names join `ADAPTER_NAMES`, and `the_core_names_no_protocol_or_vendor`
      passes (clause 34).
- [ ] Given the fuzz targets, when `cargo test -p adapter-snmp --test fuzz_replay` runs, then it
      replays the seeds of the new target; `cargo +<pinned nightly> fuzz build --fuzz-dir
      crates/fuzz` builds it, where the nightly is installed (clause 31, Q-8).
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line but the one each new
      case of an existing test needs, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `schema/scout/inventory/`, `schema/recorded/`, `crates/core-model/src/kinds.rs`,
  `crates/core-model/src/device.rs`, `crates/core-model/tests/schema.rs`,
  `crates/adapter-snmp/src/` (the reader, `mib.rs`, `simulator.rs`, `fuzzing.rs`),
  `crates/adapter-snmp/tests/`, `crates/fuzz/`, `crates/mod-inventory/src/`,
  `crates/mod-inventory/tests/`, `crates/adapter-sqlite/src/lib.rs`,
  `crates/adapter-sqlite/tests/sqlite.rs`, `crates/core-app/src/contract.rs`,
  `crates/adapter-rest/src/json.rs`, `crates/app/tests/run.rs`, `crates/app/tests/architecture.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/API-bridge-and-resolution-entries.md`: *Context*, clauses 6, 7, 9, 10, 17, 21, 22,
  29 to 32, 34 to 36, and *Enforcement*.
- `docs/adr/API-subject-data-ends-after-absence.md` clause 9; `docs/adr/ARC-protobuf-schemas.md`
  clauses 1, 6, 7; `docs/adr/ARC-ports-and-adapters.md` clause 10.
- RFC 4363 (<https://www.rfc-editor.org/rfc/rfc4363.txt>) for `dot1qVlanStaticTable`,
  `dot1qVlanStaticName`, and `dot1qVlanStatus`: read each arc and index from the RFC text.
- The dispatcher's report of the walk, by table names, as the session's prompt hands it.
- The glossary: *Bridge port*, *Complete list*, *Device*.
- The golden path: the commit that made a device list its resolved addresses, 2b51ee13, through
  the inventory, the stored body by a new tag, and the API; the reading of
  `dot1qVlanCurrentTable` and its fuzz target for the reader.
- The seams: the reader against the agents of the simulator; the inventory through its deriver
  from generated observations; the SQLite adapter by the test that reads a body of an earlier
  version; a run end to end in `crates/app/tests/run.rs`, such as
  `a_run_over_a_vlan_aware_switch_lists_the_endpoints_it_learned`.
- A hazard: a name of four letters counts anywhere in a word, so `rstp` is found in
  `firstport`. Where a name of `ADAPTER_NAMES` finds a word of the core that names no protocol,
  the session stops.

## Blocked by

- None (can start immediately). The walk of the spec comes before it.

## Mode

with the human, as point 6 set it: it is the tracer bullet of a new ADR and the first ticket that
changes the store under that pattern. The ADR stays proposed; ticket 05 is its acceptance. Stop: the
session hands off where the walk contradicts a clause the ticket implements, where a clause of the
ADR proves wrong or unclear against the code or the RFC text, where the fallback of *The store*
applies, where an existing test must change beyond the cases and prefixes named above and the line
the store criterion names, where `nuc gate` is still red after three attempts at one cause, or where
its prompt hands it no report of the walk.
