# Ticket: SNMP adapter reads system, components, interfaces, and addresses

## What to build

The scan dispatch port gets its SNMP adapter, run by the collector in the server's process. For a
job, it queries the target by SNMP v2c or v3 with the credentials of its scope and delivers
`discovery.reachable/1`, `inventory.system/1`, `inventory.component/1`, `inventory.interface/1`,
`net.address/1`, and `collect.failure/1` observations. A table read to its end is a complete list.
The collector keeps a configurable rate per collector and per target and only reads. An ADR
records the interim SNMP library and the vendored DES and 3DES padding change, with its origin,
before the code. It names the SNMP crate being split out of the Rust port of IMEdge as the
library that replaces it, so the library stays inside this adapter.

The maintainer confirmed on 2026-12-22: async-snmp 0.18 with the vendored change until the SNMP
crate of IMEdge is published on crates.io.

## Acceptance criteria

- [ ] Given an SNMP agent in the test process answering v2c, when a job queries it, then the
      system, component, interface, and address observations match what the agent serves.
- [ ] Given the same agent answering v3 with authentication and privacy, including DES, then the
      same observations arrive.
- [ ] Given an agent without ENTITY-MIB, then no failure is recorded for it and no component
      observation arrives.
- [ ] Given wrong credentials, then a `collect.failure/1` names the target, the step, and the
      reason, and no secret.
- [ ] Given a table cut off by a timeout, then its observation is marked incomplete.
- [ ] Given a stack whose third unit was replaced since the last job, when the component table is
      read to its end, then its components arrive as one complete list that replaces the
      earlier one, so the replaced unit is no longer listed; a list cut off replaces nothing
      (G-17).
- [ ] Given a rate of N requests per second per target, when a job runs, then the agent sees no
      more than N per second.
- [ ] Given any job, then the adapter sends no Set request.
- [ ] Given the workspace, then no crate but the SNMP adapter depends on the SNMP library, and the
      adapter's tests assert observations, not calls of the library.

## Read first

- Touches: `crates/adapter-snmp/`, `crates/collector/`, `vendor/`, `Cargo.toml`, `deny.toml`,
  `NOTICE`, `docs/adr/`
- Glossary: Collector, Job, Target, Credential, Complete list.
- Specification Q-2; the spec's sections *SNMP* and *Rate*; the clean-room and provenance rules
  of the specification's Constraints.
- The subject contract in the doc of `core_model::kinds`, which the inventory's identity rules
  rest on: the subject of each observation of a query names the address asked, plus the engine ID
  once known, and the observations of one query share that subject and their run. An address
  the device lists goes into `net.address/1`, never into the subject.
- Seam: the scan dispatch port against the SNMP agent of async-snmp in the test process.

## Blocked by

- docs/plan/snmp-discovery/01-golden-path.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one adapter, and a wrong result costs one revert;
- it consumes credentials through the secrets port but neither stores nor hands them out, and it
  fits under the cap of two;
- a wrong reading shows in the agent tests, which prove it right;
- stop: the ADR is written and waits for the maintainer before the code; past three failing
  attempts at one criterion, the session writes its state here and hands off.
