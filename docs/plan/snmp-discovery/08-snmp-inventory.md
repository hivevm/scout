# Ticket: SNMP adapter reads system, components, interfaces, and addresses

## What to build

The scan dispatch port gets its SNMP adapter, run by the collector in the server's process. For a
job, it queries the target by SNMP v2c or v3 with the credentials of its scope and delivers
`discovery.reachable/1`, `inventory.system/1`, `inventory.component/1`, `inventory.interface/1`,
`net.address/1`, and `collect.failure/1` observations. A table read to its end is a complete list.
The collector keeps a configurable rate per collector and per target and only reads.

The adapter queries through `proto-snmp`, the SNMP crate of the Rust port of IMEdge, as
[API-snmp-through-proto-snmp](../../adr/API-snmp-through-proto-snmp.md) proposes:

- a git dependency on <https://github.com/mbrigl/imedge>, pinned by `rev` to one commit of
  IMEdge's `main` that holds the merge of pull request #43;
- the root `Cargo.toml` patches async-snmp with IMEdge's copy at the same `rev`, as IMEdge's ADR
  `OPS-consumers-name-async-snmp-patch` asks of a consumer;
- `deny.toml` names the repository under `allow-git`
  ([OPS-rust-toolchain §9](../../adr/OPS-rust-toolchain.md));
- `NOTICE` names `proto-snmp` and IMEdge's copy of async-snmp with their origin, and carries
  IMEdge's copyright notice as Markus Brigl.

The library stays inside this adapter. Tests and the in-process agent of async-snmp reach it
through `adapter-snmp` alone.

The maintainer decided on 2026-12-22: `proto-snmp` from the start, with no interim library on
async-snmp alone and no later switch.

Outside this repository, two preconditions in IMEdge come before the code. Pull request #43 of
mbrigl/imedge, which extracts `proto-snmp`, must be merged into IMEdge's `main`, since the pin
names a commit there. The maintainer corrects the placeholder copyright holder "Maintainer" in
IMEdge's `LICENSE` to Markus Brigl, so that `NOTICE` carries the corrected line from the pinned
commit.

## Acceptance criteria

- [ ] Given an SNMP agent in the test process answering v2c, when a job queries it, then the
      system, component, interface, and address observations match what the agent serves.
- [ ] Given the same agent answering v3 with authentication and privacy, including DES, then the
      same observations arrive.
- [ ] Given a responder that pads its DES and its 3DES answers with a whole block, as pysnmp
      does, then the adapter reads both answers into observations.
- [ ] Given an agent whose interfaces carry an ifAlias, then each `inventory.interface/1`
      observation carries it as its `description`; an interface without one has it empty.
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
  `Cargo.toml`, `Cargo.lock`, `deny.toml`, `NOTICE`
- [API-snmp-through-proto-snmp](../../adr/API-snmp-through-proto-snmp.md), its *Decision* and
  *Enforcement*.
- `crates/proto-snmp/README.md` of IMEdge at the pinned commit, its section *Using it from
  another workspace*; `crates/proto-snmp/tests/des_padding.rs` there, a responder that pads DES
  and 3DES with a whole block on the public interface of async-snmp.
- Glossary: Collector, Job, Target, Credential, Complete list.
- Specification Q-2; the spec's sections *SNMP* and *Rate*; the clean-room and provenance rules
  of the specification's Constraints.
- The subject contract in the doc of `core_model::kinds`, which the inventory's identity rules
  rest on: the subject of each observation of a query names the address asked, plus the engine ID
  once known, and the observations of one query share that subject and their run. An address
  the device lists goes into `net.address/1`, never into the subject.
- Seam: the scan dispatch port against the SNMP agent of async-snmp in the test process, a
  dev-dependency of `adapter-snmp` that the patch makes IMEdge's copy.

## Blocked by

- docs/plan/snmp-discovery/01-golden-path.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one adapter, and a wrong result costs one revert;
- it consumes credentials but neither stores nor hands them out, and it fits under the cap of
  two;
- a wrong reading shows in the agent tests, which prove it right;
- stop: the ADR is written and waits for the maintainer before the code; past three failing
  attempts at one criterion, the session writes its state here and hands off.

## State (2026-12-22)

Stopped at the *Mode*'s stop. The ADR
[API-snmp-through-proto-snmp](../../adr/API-snmp-through-proto-snmp.md) is proposed and waits for
the maintainer. It replaces the earlier proposal `API-async-snmp-until-imedge-crate`, an interim
on a vendored async-snmp, which never reached main and is deleted. No code is written. The next
session starts at step 2 of the `work-tickets` skill once the ADR is accepted and IMEdge has
merged pull request #43, or revises the ADR if the maintainer asks.

What the research found, with its sources in the ADR:

- **`proto-snmp` at the head of pull request #43** (`11e9603d`, open): MIT, `publish = false`,
  async-snmp 0.18.1 and tokio as its only dependencies, no dev-dependency. `Client::query` blocks
  its caller on a tokio runtime of its own, so the adapter must not call it from a runtime thread.
  It offers get, getNext, getBulk, and walk, and no set. It keeps a DES boots file under a state
  directory the caller names, which the collector has to provide.
- **It needs all three changes of IMEdge's copy of async-snmp**, not only the padding change.
  Without the patch entry it does not compile (no `NotificationReceiverBuilder::socket`).
- **A trial workspace pinned to that head** builds, holds one async-snmp from the git source for
  the crate and for the dev-dependency with `agent`, and passes `cargo deny` with `allow-git`
  naming the repository. Without that entry, `cargo deny` fails with `source-not-allowed`.
  `cargo test -p proto-snmp` passes, its padding test among them.
- **IMEdge's padding test does not run here.** `cargo test --workspace` skips the crates of a git
  dependency, and OPS-rust-toolchain §4 fixes the commands of `check-build.sh`. So the adapter
  needs a responder of its own that pads DES and 3DES with a whole block; the in-process agent of
  async-snmp never does. The new criterion above holds it.
- **`Operation::Walk` returns an error, not the bindings read so far, when a table is cut off.**
  The criterion on an incomplete table likely needs GetBulk steps of the adapter's own. The ADR
  leaves the choice open.
- **async-snmp 0.20.0** fixes the padding for DES and not for 3DES; this no longer bears on the
  ticket, since IMEdge decides its async-snmp.

Open for the maintainer:

- The merge of pull request #43 of IMEdge and the corrected copyright line, before the pin.
- The plan's spec still names async-snmp as an interim library and a later switch to IMEdge's
  crate: its section *SNMP*, its *Out of scope*, and its ticket list. Ticket 09's seam names the
  agent of async-snmp, which still holds. The spec's text waits for the maintainer.
- Clause 1 of the ADR routes every SNMP agent of other crates through `adapter-snmp`. That binds
  the simulator of the load test and the end-to-end tests.
- **The scan dispatch port and the secrets port.** Main has neither. The proposal, for the
  maintainer to choose:
  - Ticket 08 defines the scan dispatch port in `crates/core-app/`, since its adapter is the
    port's first.
  - The trait of the secrets port is defined in ticket 07, with the maintainer, since that ticket
    works on credential code with the human
    ([DEV-agent-harness §11](../../adr/DEV-agent-harness.md)).
  - Until then, ticket 08 takes the credentials of a target through a plain parameter of the job,
    with no store and no lookup. Ticket 10 then wires the secrets port to fill that parameter.
  - The other choice is that ticket 08 defines the secrets port's trait itself. That puts a
    credential interface into unattended work.
