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

- Touches: `crates/adapter-snmp/` (new), `crates/collector/` (new), `crates/core-app/` (the
  scan dispatch port, which main does not have yet), `crates/app/tests/architecture.rs`,
  `vendor/` (new), `Cargo.toml`, `Cargo.lock`, `deny.toml`, `NOTICE`, `docs/adr/`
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

## State (2026-12-22)

Stopped at the *Mode*'s stop: the ADR
[API-async-snmp-until-imedge-crate](../../adr/API-async-snmp-until-imedge-crate.md) is proposed
and waits for the maintainer. No code is written. The next session starts at step 2 of the
`work-tickets` skill once the ADR is accepted, or revises the ADR if the maintainer asks.

What the research found, with its sources in the ADR:

- **async-snmp 0.20.0 came out on 2026-12-22.** It accepts a whole block of padding after DES by
  default, but still refuses it after 3DES (`accepts_nonstandard_padding` returns `false` for
  `Des3`). 0.19.1 keeps the limit of 0.18.1. The maintainer's choice of 0.18 with the copy
  predates this. The ADR keeps the confirmed choice and names 0.20.0 as the strongest
  alternative, for the maintainer to weigh at acceptance.
- **The change to take over** is the padding change alone: the limit of `decode_scoped_pdu` for
  DES and 3DES from seven to eight octets, its comments, and its unit tests. IMEdge's copy of
  0.18.1 carries two more changes, a caller-bound socket for notifications and client sockets
  without `SO_REUSEADDR`. Neither is taken over.
- **The build:** `[patch.crates-io]` to `vendor/async-snmp`, with `exclude = ["vendor"]`.
  Without the exclusion, cargo refuses to read the copy on its own. A trial workspace with this
  project's `deny.toml`, unchanged, passes `cargo deny check licenses advisories bans sources`.
  `Cargo.lock` lists the copy without a source.
- **The in-process agent of async-snmp 0.18.1 never pads a whole block.** So the criterion on v3
  with DES passes without the change. The test that shows the change needs a responder of its
  own that pads as pysnmp does. The ADR's *Enforcement* names it.
- **The IMEdge SNMP crate does not exist yet.** IMEdge's tree holds an SNMP adapter on its own
  patched async-snmp 0.18.1 and no crate split out of it.

Open for the maintainer:

- 0.18.1 with the copy, or 0.20.0, with or without a copy for 3DES.
- The copyright holder for `NOTICE`. IMEdge's `LICENSE` names "Maintainer", a placeholder.
- Clause 1 of the ADR routes every SNMP agent of other crates through `adapter-snmp`. That binds
  the simulator of the load test and the end-to-end tests, which would otherwise depend on
  async-snmp's agent directly.
- Main has neither the scan dispatch port nor the secrets port. This ticket must add the scan
  dispatch port to `crates/core-app/`. The credential store's ticket brings the secrets port's
  first adapter. Whether this ticket defines the secrets port, or takes credentials in the job
  until then, is open.
  [DEV-agent-harness §11](../../adr/DEV-agent-harness.md) forbids unattended work on code that
  hands out credentials.
