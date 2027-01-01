# Ticket: The routing neighbours are listed with the device

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. Right after the tracer
     bullet, so the operator sees the first neighbours through the API before more readings are
     built. It changes the store by the pattern the maintainer approved in advance (decision 7 of
     the maintainer's answers of 2027-01-01). Every value here is a documentation value. -->

## What to build

An operator who lists a router through the API sees its routing neighbours with the device, per
protocol, as the lists in force of its subjects. This implements API-routing-neighbours, clauses
18 to 20, 22, and 23:

- The device gains its routing neighbours. The inventory lists the lists in force of
  `routing.neighbor/1` of its subjects, per protocol, as it lists its interfaces. A complete list
  of one protocol replaces that protocol's list alone (clause 18).
- No rule of the inventory reads `router_id` or `local_router_id` (clause 19).
- No rule of the topology reads the kind, and a test pins it (clause 20).
- `adapter-sqlite` stores the field in the device's stored body (clause 22; *The store* below).
- The REST adapter lists the field with the device (clause 23).
- The glossary gains *Routing neighbour* and *Router ID*.
- The entry of the inventory in `docs/ARCHITECTURE.md` names the device's routing neighbours.

**The store (decision 7).** This ticket touches `crates/adapter-sqlite/src/`. It follows the one
pattern the maintainer approved in advance, as for G-11: the routing neighbours are a new field of
the device's stored body, by the next free tag, with no new table and no new schema version. A
body stored before reads with the field empty. **The fallback:** where the field needs a new
table, a new schema version, or a step of the migrations, the approval does not hold. The session
then stops before it changes the store, writes what it found here, and hands off. This ticket then
runs with the maintainer.

The size is about 320 lines with this file's deletion.

## Acceptance criteria

- [ ] Given generated observations of a router with a complete OSPF list of the neighbours
      192.0.2.2 and 192.0.2.3, and then a complete OSPF list of 192.0.2.2 alone, when the inventory
      derives, then the device lists 192.0.2.2 alone. Given an incomplete OSPF list of 192.0.2.4
      after it, then the device lists 192.0.2.2 and 192.0.2.4. A test of
      `crates/mod-inventory/tests/` cites `Verifies: API-routing-neighbours G-12` (clause 18).
- [ ] Given a complete BGP list of the peer 198.51.100.2 and then a complete OSPF list with no
      entry, when the inventory derives, then the device still lists the BGP peer (clause 18).
- [ ] Given two devices with other strong identifiers that report the same `local_router_id`
      192.0.2.1, when the inventory derives, then they stay two devices (clause 19).
- [ ] Given a device body stored before this ticket, when the SQLite adapter reads it, then the
      device's routing neighbours are empty. Given a device with routing neighbours, when stored and
      read back, then they are equal. The device of `core_app::contract::device` gains the field
      with a value (clause 22).
- [ ] Given a run over an agent of the simulator that serves a router with two OSPF neighbours,
      when the API lists the router, then it lists both with their addresses, router IDs, and
      states. A test in `crates/app/tests/run.rs` cites the ADR and G-16 (clauses 18, 23).
- [ ] Given generated observations of two devices that report each other as routing neighbours
      and no neighbour report, when the topology derives, then no link joins them. A test of
      `crates/mod-topology/tests/` cites `Verifies: API-routing-neighbours`. The test is a pin
      (clause 20).
- [ ] Given the existing tests of the inventory, the store, the topology, and the runs, when they
      run, then they pass. `git diff <base>...HEAD -- crates/*/tests/` removes no line but the one
      line each test reading a body of an earlier version needs, as 2b51ee13 did for the resolved
      addresses.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/core-model/src/device.rs`, `crates/mod-inventory/src/`,
  `crates/mod-inventory/tests/`, `crates/adapter-sqlite/src/lib.rs`,
  `crates/adapter-sqlite/tests/sqlite.rs`, `crates/core-app/src/contract.rs`,
  `crates/adapter-rest/src/json.rs`, `crates/mod-topology/tests/`, `crates/app/tests/run.rs`,
  `docs/GLOSSARY.md`, `docs/ARCHITECTURE.md`.
- `docs/adr/API-routing-neighbours.md`: clauses 18 to 20, 22, 23, and *Enforcement*.
- `docs/adr/API-subject-data-ends-after-absence.md` clause 9.
- The glossary: *Complete list*, *Device*.
- The golden path: the commit that made a device list its resolved addresses, 2b51ee13, and the
  device's VLANs of G-11, through the inventory, the stored body by a new tag, and the API.
- The seams: the inventory through its deriver from generated observations; the SQLite adapter by
  the test that reads a body of an earlier version; a run end to end, such as
  `a_run_over_an_idle_switch_lists_its_vlans`.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/01-a-router-s-ospf-neighbours-are-sent.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 7, a diff and `nuc gate` the last.
- The scope is one field of the device through the inventory, the store, and the API. A wrong
  result costs one revert.
- It changes the store only by the pattern the maintainer approved in advance (decision 7). It
  changes no ADR and not the specification, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a list that a test finds wrong, or as an earlier body that no longer
  reads. The review reads the diff. Criteria 1 and 4, seen to fail before the change, prove it
  right.
- Stop: the session writes what it found here and hands off where the fallback of *The store*
  applies, where an existing test must change beyond the line criterion 7 names, or where
  `nuc gate` is still red after three attempts at one cause.
