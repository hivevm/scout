# API-failures-are-complete-lists: Each query sends its failures as one complete list under the asked address, with a field whether the target answered, and the topology counts silence from these lists alone

- **Status:** ⚪ superseded by API-lists-in-force-by-order
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port of `crates/core-app/`, `crates/core-model/`, `crates/mod-topology/`, the tests of stale links in `crates/app/tests/`

## Context

Ticket 17 of snmp-discovery takes two criteria from ticket 16:

- A device that fails, answers, and fails again with the same step and reason must count as
  silent, and its links must turn stale.
- A device that answers, fails, and answers again with unchanged facts must count as answering,
  and its links must not stay stale.

Neither holds today, for two reasons:

- The repository stores only what differs from the last stored state of its key: scope, subject,
  and kind. The second equal `collect.failure/1` is dropped. So is every observation of an
  unchanged answer after a failure. `mod-topology` then reads the device's latest run wrong in
  both cases.
- The subjects differ. A failure before the engine ID is known names the asked address alone. An
  answer, and the failure of a table cut off in it, name the address and the engine ID. So a
  failure and the answer that follows it are not one key to the repository.

The maintainer decided on 2026-12-23, as the sixth question of
[ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md) answer
(a), that each query sends its failures as a complete list of `collect.failure/1` under the asked
address alone. A query without a failure sends the complete, empty list. An added field says
whether the target answered. The list then changes at each change between answer and failure.
The repository stores each change and drops a steady state, with no change of its key or its rule
of dropping. This ADR gives that decision its form.

The forces:

- **G-17**: a device that did not answer removes nothing; its links turn stale. The rule of
  silence must see a repeated failure and an answer after a failure, though the repository drops
  an unchanged state.
- **Q-3** (trustworthy results): a link marked stale while its device answers, or kept fresh
  while it is silent, misleads the security team.
- **Q-4** (evolvability): no protocol name stands in the core. The rule of silence must not know
  which step of which protocol means "no answer"
  ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)).
- **Q-5** (scalability): the spec stores no unchanged state again. A steady device must store
  nothing per run.
- **Q-6** (offline testability): the criteria are decided by the core fed with generated batches,
  against both adapters of the repository.
- [ARC-protobuf-schemas §5, §6, §7](ARC-protobuf-schemas.md): only a domain module decodes a
  payload. A schema of one version only adds fields. Each version has recorded bytes that a test
  decodes. So the collector may encode a failure but must not decode one a reader sent, and the
  added field must keep the old bytes readable.
- The scan dispatch port says a query that fails returns `collect.failure/1` observations. So a
  query that sends no failure answered.
- No release of Scout has shipped (no tag). No stored data from before this change has to be read
  the old way.

### Questions for the maintainer

The maintainer was not in the session that wrote this proposal. Each question names the
alternatives and the recommendation. The *Decision* below follows the recommendations, and the
answers revise it.

1. **The form of the added field.**
   - (a) `bool answered = 4`. Unset, it reads as "did not answer". An old failure, or one from a
     source that does not set it, then counts towards silence, and a link turns stale rather than
     staying fresh. Stale removes nothing (G-17).
   - (b) `bool silent = 4`. Unset, it reads as "answered". A source that forgets it never makes a
     device silent, which hides a failure (Q-3).
   - (c) An enum `Outcome` with `UNSPECIFIED`, `ANSWERED`, and `SILENT`. It tells an old failure
     apart, but no stored data needs that, and the rule then has a third case to decide.
   - **Recommended: (a).** It is the maintainer's wording, and its default errs towards stale.
2. **Who closes the list.**
   - (a) The reader sets `answered` on each failure it sends. The collector sets the subject of
     each failure to the asked target, which is a field of the envelope, not of the payload. The
     collector sends the empty list when the reader sent no failure. The `Reader` trait keeps its
     signature and gains the duty in its documentation.
   - (b) The `Reader` trait returns its failures as values, step and reason, and whether the
     target answered, beside its observations. The collector encodes every `collect.failure/1`.
     The form stands in one place, so a second reader cannot break it. It changes the trait and
     moves the failures of `adapter-snmp` out of its query, for one reader today.
   - (c) The collector decodes the failures a reader sent and sets the field. It breaks
     [ARC-protobuf-schemas §5](ARC-protobuf-schemas.md).
   - (d) Each reader builds the whole list, the empty one too. Each reader repeats the rule of the
     empty list.
   - **Recommended: (a).** It is the least change, and the tests through the scan dispatch port
     hold the form. (b) is the remedy when a second reader comes.
3. **The rule of silence of a device asked at several addresses.** A router in the ranges is
   asked at each of its addresses that answer. Each address has a list of its own.
   - (a) Per asked address. For each address that resolves to the device, the latest stored list
     of that address counts. A device is silent where the latest list of every one of its
     addresses says the target did not answer. One address that stops answering leaves the device
     answering while another answers. An address that is no longer asked keeps its last list, so a
     device that answered there once never turns silent. That is the gap of the backlog item on a
     subject no longer asked, extended to silence.
   - (b) Per device and run. A device's latest run is the run of the last stored list of any of
     its addresses. It is silent where no list of that run says the target answered. One address
     that stops answering while another answers unchanged makes the device silent, since the
     answering address stores nothing in that run. Its links turn stale wrongly in every such run.
   - (c) As (b), with the answers of the run as today's `ANSWERS` count them. An unchanged answer
     stores nothing, so (c) fails as (b) does.
   - **Recommended: (a).** A router with one address down is common. An address that leaves the
     ranges is rarer, and the backlog item already holds the remedy's question.

Decided in this proposal along the maintainer's earlier lines, for the maintainer to overturn:

- A table cut off in a query that answered stays a failure of the list, with `answered` set, as
  the maintainer kept it in the SNMP adapter. A table cut off in every run with the same reason is a
  steady state and stores nothing.
- The empty list is one observation whose payload sets `target` and `answered` alone, as the
  empty neighbour list sets its protocol alone. Its step is empty.
- The rule of silence reads failure lists alone. The list of kinds that answer in
  `mod-topology`, and the note on it in `core_model::kinds`, go. Stored data from before the
  change is not read the old way, since no release has shipped.

## Decision

We will send the failures of each query as one complete list under the asked address, and count a
device's silence from these lists alone.

1. `collect.failure/1` must gain the field `bool answered = 4`.
   - It must say whether the target answered the query that sent the failure.
   - A failure that leaves it unset counts as one of a target that did not answer.
2. Each query must send its failures as one complete list of `collect.failure/1`.
   - Every failure of the list must name the asked address alone as its subject.
   - Every failure of one list must carry the same value of `answered`.
   - A table cut off in a query that answered must be a failure of the list, with `answered` set.
3. A query without a failure must send the complete, empty list.
   - The empty list is one complete observation of `collect.failure/1`.
   - Its payload must set `target` and `answered` alone, and its step must be empty.
4. The reader must set `answered` on each failure it sends.
   - The collector must set the subject of each failure to the asked target.
   - The collector must send the empty list when the reader sent no failure.
   - The collector must not decode a payload a reader sent
     ([ARC-protobuf-schemas §5](ARC-protobuf-schemas.md)).
5. The repository's key and its rule of dropping must not change.
6. `mod-topology` must count a device's silence from the failure lists alone.
   - For each address that resolves to the device, the latest stored list of that address counts.
   - A device must count as silent where the latest list of every one of its addresses says the
     target did not answer.
   - An observation of another kind must not decide whether a device is silent.

**Out of scope:**

- the lists of a subject no longer asked, which the backlog item on it holds, now for silence too;
- how the API shows the failures of a run;
- a second reader, which takes the duty of clause 4 as it stands.

## Latitude

- The wording of a step and of a reason. No ADR.
- Where the collector adds the empty list, before or after the reader's observations in the batch.
  No ADR.
- How `mod-topology` finds the latest list of an address, as long as it follows the order stored.
  No ADR.

## Alternatives considered

- **The repository stores an unchanged state again after a failure of its subject** (the sixth
  question of ARC-topology-derives-after-the-inventory, b) — it names a kind in the repository,
  and it misses where the subjects of a failure and an answer differ.
- **The repository keeps per key the last run that sent it, and the core derives on every batch**
  (the same question, c) — API-sqlite-transaction-per-batch rejected deriving every batch, for
  Q-5.
- **A field `silent`** (question 1 b) — its default hides a failure.
- **An enum of three outcomes** (question 1 c) — a third case for data that does not exist.
- **The reader returns failures as values** (question 2 b) — a change of the trait for one
  reader. It stays the remedy for a second one.
- **The collector decodes the reader's failures** (question 2 c) — breaks
  [ARC-protobuf-schemas §5](ARC-protobuf-schemas.md).
- **Each reader builds the whole list** (question 2 d) — each reader repeats the empty list.
- **Silence per device and run** (question 3 b and c) — one address down makes an answering
  device silent.
- **No decision** — both criteria stay false. A device that fails twice keeps fresh links, and one
  that answers again keeps stale ones, against G-17 and Q-3.

## Sources / Prior art

- The feature spec of snmp-discovery, its sections *Links*, *Discovery*, and *Storage*, and its
  tickets 09, 14, 16, and 17.
- [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md), its
  Context's sixth question and its answer;
  [ARC-protobuf-schemas](ARC-protobuf-schemas.md);
  [ARC-ports-and-adapters](ARC-ports-and-adapters.md);
  [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md).
- The code as of this proposal: `schema/scout/collect/failure/v1/failure.proto`, `dispatch` and
  `unreadable_target` in `crates/collector/src/lib.rs`, `read`, `Query::cut`, and `failure` in
  `crates/adapter-snmp/src/read.rs`, `close` in `crates/adapter-snmp/src/neighbours.rs`,
  `ScanDispatch` and `Repository::append` in `crates/core-app/src/ports.rs`, the module
  documentation of `crates/core-model/src/kinds.rs`, and `silent` and `Devices::find` in
  `crates/mod-topology/src/lib.rs`.
- The backlog item on a subject no longer asked.
- No external source was consulted. The decision adds a field to a schema of the project and
  adds no dependency. That an old payload decodes the new field as unset is held by the test of
  the recorded bytes ([ARC-protobuf-schemas §7](ARC-protobuf-schemas.md)).

## Consequences

- Positive: a repeated failure and an answer after a failure change the stored state, so the
  topology reads them, which serves G-17 and Q-3.
- Positive: a steady device, answering or failing, stores no failure list per run, which serves
  Q-5.
- Positive: the core no longer keeps a list of the kinds that answer. A new kind a query delivers
  needs no entry in `mod-topology`, which serves Q-4.
- Negative / trade-offs: every query that answers for the first time, or again after a failure,
  stores one more observation, the empty list.
- Negative / trade-offs: an address no longer asked keeps its last list, so a device that once
  answered there never turns silent. The backlog item on a subject no longer asked grows by this
  case.
- Negative / trade-offs: a reason whose text varies from run to run, such as a count, stores the
  list again in every run.
- Follow-ups: the feature spec's list of kinds names `collect.failure/1` with target, step, and
  reason; it gains the field.
- Follow-ups: the move of the failures into the reader's return value, when a second reader
  comes.

## Enforcement

- The tests in `crates/app/tests/topology.rs`, which run the core wired by `app` against both
  adapters, cite this ADR with `Verifies: API-failures-are-complete-lists`:
  - a device that fails, answers, and fails again with the same step and reason has its links
    listed as stale (clauses 2, 5, 6);
  - a device that answers, fails, and answers again with unchanged facts has its links no longer
    listed as stale (clauses 3, 5, 6).
- Tests of `collector` through the scan dispatch port cite this ADR:
  - a query that answered without a failure sends the complete, empty list under the asked
    address, `answered` set (clauses 3, 4);
  - a query that did not answer sends its failures under the asked address alone, `answered`
    unset (clauses 2, 4);
  - a target that is no address sends its failure under that target, `answered` unset
    (clauses 2, 4).
- A test of `adapter-snmp` cites this ADR. A table cut off in a query that answered gives a
  failure under the asked address alone, `answered` set (clause 2).
- A test of `mod-topology` cites this ADR. A device asked at two addresses, one of which stops
  answering while the other answers, is not silent (clause 6).
- The test of `core-model` decodes the recorded bytes of `collect.failure/1` with and without the
  field ([ARC-protobuf-schemas §7](ARC-protobuf-schemas.md)), and holds clause 1.

**Not mechanically decidable:** that the collector decodes no payload a reader sent (clause 4).
No test sees a decode that yields the same bytes. Review reads the collector.
