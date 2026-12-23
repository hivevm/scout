# ARC-collector-between-core-and-protocols: The collector is a role of its own between the core and the protocol adapters, behind a synchronous scan dispatch that cannot fail and takes the credentials beside the job

- **Status:** 🟢 accepted
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/collector/`, the scan dispatch port of `crates/core-app/`, `Job` and the doc of `Credential` in `crates/core-model/`, `schema/scout/job/`, the protocol adapters that implement the reader, now `crates/adapter-snmp/`, the wiring of the collector in `crates/app/`, the roles of the architecture test in `crates/app/tests/`

## Context

Ticket 08 of snmp-discovery built the first outbound port to the network and the crate behind it.
The shape it left, as of PR #29:

- `core-app` defines `ScanDispatch` with two methods.
  - `dispatch(&self, job: &Job, credentials: &[Credential]) -> Batch` queries the job's target.
  - `discard(&self)` drops every credential and derived key the adapter keeps.
- The crate `collector` implements the port as `Collector<R: Reader>`.
  - It paces each request by a rate per collector and a rate per target.
  - It stamps what its reader observed with an id, the source, the time, and the job's scope.
  - It closes the failures of a query into one complete list
    ([API-failures-are-complete-lists](API-failures-are-complete-lists.md)).
  - It hands a discard of the port to its reader.
- `collector` defines the trait `Reader`. `adapter-snmp` implements it.
  - `read(&self, target: IpAddr, credentials: &[Credential], pace: &Pace<'_>) -> Vec<Observation>`
    queries one target and waits on the pace before each request.
  - `discard(&self)` drops the credentials and keys the reader keeps.
- `adapter-snmp` depends on `collector` and `core-model`, and on `core-app` only for its tests.
- The architecture test knows the roles model, app, module, adapter, and wiring. It gives
  `collector` the role `Other`, as it does `fuzz`.

No ADR decides this shape. [ARC-ports-and-adapters](ARC-ports-and-adapters.md) leaves the shape
of each port's signature to an ADR of its own. Its clauses name core crates, adapter crates, and
the wiring crate, and no role between them.
[ARC-synchronous-core](ARC-synchronous-core.md) makes every port synchronous, and leaves the
async API of a remote collector to the separate collector.

The review of ticket 08 named the seams, and its hand-off listed them under *Doubts*:

- `collector` is not named `adapter-*`, and `adapter-snmp` implements a trait of `collector`, not
  a port. The maintainer kept this role (finding 11), for the next design revision.
- The port returns `Batch`, not `Result`: every failure is an observation.
- The tree holds no record that the maintainer chose the credentials as a plain parameter.
- The port's first wording let its adapter keep credentials until the process ends. Ticket 07 of
  snmp-discovery replaced that by the discard
  ([SEC-credentials-sealed-in-sqlite §13](SEC-credentials-sealed-in-sqlite.md)).

The maintainer decided on 2026-12-23 (revision questions, item 7) to record the shape as built,
with `collector` as a role of its own between the core and the protocol adapters. The credentials
go beside the job, decided together with ticket 07 of snmp-discovery. The doc of `Credential`
still says that a job carries them.

The forces:

- **Q-1** (credential security): a credential is handed out per job and per scope, and is never
  stored in clear. A serialized job would carry it wherever the job goes.
- **Q-2** (non-intrusiveness): the rates hold for every protocol. Pacing in each reader would
  repeat the rule, and a second reader may break it.
- **Q-4** (evolvability): a new protocol is a new reader and changes no part of the core. A
  reader that implemented the port would repeat the stamping and the failure list.
- **Q-6** (offline testability): the collector is tested through the port with a fake reader,
  without a network. The core is tested with a fake dispatch.
- A failure of a query is a finding about the network, not an error of the system. The topology
  counts silence from the failure lists
  ([API-failures-are-complete-lists](API-failures-are-complete-lists.md)).
- The architecture test lets only `app` depend on both an adapter and `core-app`. So `collector`,
  which implements the port, cannot depend on the adapter, and the adapter implements the
  collector's trait instead.

A reader without this conversation would take `collector` for a misnamed adapter, or the
`Batch` without `Result` for a missing error path, and try to fix them.

## Decision

We will keep `collector` between the core and the protocol readers, behind a synchronous,
infallible scan dispatch that takes the credentials beside the job.

1. The crate `collector` has the role collector. It is neither a core crate, an adapter crate,
   nor the wiring crate. This adds a role to clauses 1 to 3 of
   [ARC-ports-and-adapters](ARC-ports-and-adapters.md).
2. `collector` may depend on `core-model` and `core-app`.
   - It must not depend on an adapter crate or on `app`.
   - It must not depend on a protocol library. The network is its reader's.
   - A core crate must not depend on `collector`.
3. `collector` must implement the port `ScanDispatch` of `core-app`.
   - `app` builds each collector, hands it its reader, and wires it to the core.
4. `ScanDispatch::dispatch` must take a job and the credentials of the job's scope, and return a
   `Batch`.
   - It is synchronous, as [ARC-synchronous-core](ARC-synchronous-core.md) asks.
   - It returns no `Result`. A query that fails returns its failures as `collect.failure/1` in
     the batch.
5. The credentials must stay a parameter beside the job.
   - `Job` and its Protobuf message must not hold a credential.
   - The core hands the dispatch only the credentials of the job's scope
     ([SEC-credentials-sealed-in-sqlite §8](SEC-credentials-sealed-in-sqlite.md)).
   - The collector and its reader must not write a credential anywhere, log it, return it, or
     name it in an observation.
6. `ScanDispatch::discard` must be synchronous and cannot fail.
   - `collector` must hand it to its reader.
   - After it, neither keeps a credential or a key derived from one.
7. A protocol adapter must implement the trait `Reader` of `collector`, not the port.
   - It may depend on `collector` and `core-model`.
   - It must not have a normal dependency on `core-app`.
8. `Reader::read` must take a target address, the credentials, and the pace, and return
   observations.
   - It is synchronous and returns no `Result`, as the dispatch does.
   - It must wait on the pace before each request it sends.
   - It must leave the id, the source, the time, and the scope of an observation to the collector.
9. The collector alone must keep the rates, stamp the observations, and close the failure list of
   a query.

**Out of scope:**

- the wire form of a job and its credentials for a collector outside the server's process, and
  the async API of such a collector;
- the contract test of the readers, which comes with the second reader;
- the move of a reader's failures into its return value, which
  [API-failures-are-complete-lists](API-failures-are-complete-lists.md) leaves to a second reader;
- how a run drives the dispatch, which the ticket that runs discovery end to end decides;
- a collector of several protocols at once.

## Latitude

- The types of the pace, such as `Pace` and `Slot`, and the margin of the rates. No ADR, as long
  as the collector keeps the rates.
- The form of an observation's id. No ADR.
- Whether `app` builds one collector per protocol or per rate setting. No ADR.

## Alternatives considered

- **`collector` named `adapter-*`, an adapter of the scan dispatch** — it carries no technology,
  against clause 2 of [ARC-ports-and-adapters](ARC-ports-and-adapters.md). The protocol adapter
  would then depend on another adapter, which the architecture test refuses.
- **Each protocol adapter implements `ScanDispatch` itself, with the collector as a library** —
  the adapter then depends on `core-app` and on the library. It must call the pacing, the
  stamping, and the failure list itself, so each new reader repeats them and may forget one,
  against Q-2 and Q-4.
- **The collector inside the core, in `core-app`** — the pacer reads a clock and sleeps. Clause 9
  of [ARC-ports-and-adapters](ARC-ports-and-adapters.md) keeps a clock out of the domain, and
  Q-6 asks for tests the same way every time.
- **`dispatch` returns `Result<Batch, _>`** — a failed query is an observation that the topology
  counts ([API-failures-are-complete-lists](API-failures-are-complete-lists.md)). An error beside
  it would be a second channel for the same finding, and the core would have to decide which
  wins.
- **`dispatch` async** — [ARC-synchronous-core](ARC-synchronous-core.md) bars async ports.
- **The credentials as a field of `Job`** — the job is a Protobuf message. The credentials would
  gain a serialized form and reach a store, a log, or a wire with the job, against Q-1.
- **The collector fetches the credentials itself, through a secrets port** — the collector would
  need the store and the key, and the rule that a job gets only its scope's credentials would
  move out of the core.
- **The adapter keeps credentials until the process ends** — the first wording of the port. A
  deleted credential would live on in memory, against Q-1. Ticket 07 of snmp-discovery replaced
  it by the discard.
- **No decision** — the architecture test keeps `collector` as `Other`, which no rule binds. Nothing
  then stops a later session from renaming it, wiring the adapter to the port, or moving the
  credentials into the job.

## Sources / Prior art

- The hand-off of ticket 08 of snmp-discovery, its *Summary* and *Doubts*, and the review of
  ticket 08, its findings 2 and 11 and its note on the plain parameter (PR #14).
- [SEC-credentials-sealed-in-sqlite](SEC-credentials-sealed-in-sqlite.md), its clauses 8 and 13,
  and PR #29, which left the shape recorded here.
- [ARC-ports-and-adapters](ARC-ports-and-adapters.md),
  [ARC-synchronous-core](ARC-synchronous-core.md), and
  [API-failures-are-complete-lists](API-failures-are-complete-lists.md).
- The code as of this proposal: `crates/collector/src/lib.rs`, `ScanDispatch` in
  `crates/core-app/src/ports.rs`, `crates/adapter-snmp/src/lib.rs` and its manifest,
  `schema/scout/job/v1/job.proto`, and `role` in `crates/app/tests/architecture.rs`.
- The OpenTelemetry Collector's split into receivers and pipeline
  (<https://opentelemetry.io/docs/collector/architecture>), as
  [ARC-ports-and-adapters](ARC-ports-and-adapters.md) cites it. It keeps the protocol in
  receivers and the shared processing outside them. Not read again for this proposal.
- No other external source was consulted. The decision records a shape that is built and adds no
  dependency.

## Consequences

- Positive: a new protocol is one reader. The rates, the stamps, and the failure list stay in one
  place, which serves Q-2 and Q-4.
- Positive: no credential has a serialized form, which serves Q-1.
- Positive: the architecture test names the role, so a rule binds it instead of `Other`.
- Negative / trade-offs: a fourth role beside core, adapter, and wiring. A reader of the
  architecture must learn it.
- Negative / trade-offs: the reader's trait lives outside the core, so it is a seam that no port
  rule covers. This ADR's clauses 7 and 8 bind it instead.
- Negative / trade-offs: a collector outside the server's process needs a wire form for the
  credentials. That needs a new decision.
- Follow-ups: the doc of `Credential` in `core-model` says that the scan dispatch takes the
  credentials beside a job.
- Follow-ups: the architecture test and `docs/ARCHITECTURE.md` name the role collector in place
  of `Other`. `fuzz` keeps the role `Other`.
- Follow-ups: the contract test of the readers, with the second reader.

## Enforcement

- The architecture test in `crates/app/tests/architecture.rs` cites this ADR with
  `Verifies: ARC-collector-between-core-and-protocols`. It gives `collector` a role of its own
  and fails on each of these:
  - a core crate that depends on `collector` (clause 2);
  - `collector` depending on an adapter crate or on `app` (clause 2);
  - an adapter crate that depends on `collector` and has a normal dependency on `core-app`
    (clause 7).
- The tests of `collector` through the port, in `crates/collector/tests/collector.rs`, cite this
  ADR. They hold that the collector stamps the observations, keeps the rates, closes the failure
  list, and hands the discard to its reader (clauses 6, 9).
- The compiler holds the signatures of clauses 4, 6, and 8, and that `collector` implements the
  port (clause 3).

**Not mechanically decidable:** three properties.

- That `collector` depends on no protocol library (clause 2). A list of such libraries would never
  be complete, so review decides it.
- That `Job` and its message hold no credential (clause 5). A field may carry one under any
  name, so review of `schema/scout/job/` decides it.
- That the collector and its reader never write or log a credential (clause 5). The tests of
  `adapter-snmp` show none in a batch, but no test sees every path. Review decides it.
