# API-derive-per-wave: The repository commits each batch of a run without its derivation and marks its scope, and the core derives each marked scope once per wave, from its observations and its modules' earlier results

- **Status:** 🟡 proposed
- **Date:** 2026-12-24
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-sqlite/`, the Repository port, the observation intake, `Core`, the derive input, and the Deriver of `crates/core-app/` and its contract tests, the steps of a run in `crates/core-app/`, `crates/adapter-memory/`, `crates/mod-*/`, the wiring of the repository and the driver of the runs in `crates/app/`, every crate that adds rusqlite
- **Supersedes:** [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md), [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md)

## Context

The load test of ticket 12 of snmp-discovery stopped at its fourth criterion. Its measurements, on
the Dev Container with 24 cores and a release build:

- A first run over 1,000 simulated devices took 179 s; over 5,000 it took 4,269 s, 1.17 devices
  per second. Five times the devices took 23.9 times as long, an exponent of 1.97.
- By the square, 50,000 devices take about 119 h. **Q-5** asks for 4 h, about 3.5 devices per
  second.
- A second run without changes took 1 s for 5,000 devices and stored nothing. The queries, the
  collector, and the runner are thus not the cost.
- `scout serve` used about one core throughout the first run.

The cause, read from the code: `Core::submit` hands each job's batch to `Repository::append` with
`Core::derive`. For each scope the batch changed, `Core::derive` reads every stored observation of
the scope and runs each domain module over the whole scope. The k-th device of a run so costs work
in proportion to the k devices before it, and a run of n devices costs n²/2 of it. The SQLite
adapter holds its one connection under a lock for the whole append, the derivation included, so
the 32 workers of a run wait on it one after the other.

Two accepted ADRs bind this shape:

- [API-sqlite-transaction-per-batch §4](API-sqlite-transaction-per-batch.md): the port takes a
  batch and its derivation as one unit of work, and the core reads the observations of each
  changed scope inside it.
- [ARC-derivers-read-their-earlier-results §2](ARC-derivers-read-their-earlier-results.md): the
  core reads a module's earlier results inside the unit of work of the batch.

A PostgreSQL adapter behind the same port would still derive the whole scope per batch. What
changes the order is how often the core derives, not the store. The maintainer decided the
direction on 2026-12-24: the core derives a scope once per wave or run, instead of once per batch.

The intake, as of this proposal:

- The runner's jobs: `Runner::run_job` queries a target through `Runner::query` and the gate, and
  `Runner::take_in` hands the batch to `ObservationIntake::submit`. The planner, `mod-discovery`,
  plans from the neighbour reports the run keeps in memory, not from derived results. Deferring the
  derivation thus changes no plan.
- The driver of the runs, `drive` in `crates/app/src/run.rs`, works the jobs of a run a wave at a
  time. A wave is what one call of `Runner::next` yields. The next wave starts after every job of
  the wave returned.
- A wave's targets are the neighbours the wave before reported for the first time, so a run holds
  at most one wave more than its hop limit, 17 under the bound of `HOP_LIMIT_BOUND`. A run over a
  range alone holds one wave.
- The REST adapter writes a correction and a link set by hand as a batch of one observation, through
  the same `submit`. An operator who sets a link expects to list it in the next request.
- The collector returns its batch to the runner. It calls no intake itself
  ([ARC-collector-between-core-and-protocols §4](ARC-collector-between-core-and-protocols.md)).
- A run belongs to one scope, and the collector stamps that scope on each observation of its jobs.

The forces:

- **Q-5**: a run of n devices must cost work in proportion to n, not n².
- **Q-3** (trustworthy results): a listed device or link must not overstate. A result derived from
  fewer observations than the store holds is older, not wrong. A completed run whose results lack
  its own observations overstates the run.
- **Q-6** (offline testability): when a derivation runs must follow from the steps of a run, not
  from a clock, so that a test decides it.
- [ARC-synchronous-core §5](ARC-synchronous-core.md): `app` drives a run, and the core offers its
  steps as synchronous functions. The end of a wave is such a step.
- [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md): a domain module derives from its input
  alone. Whatever a derivation covers, its input is the whole scope, as today.
- [ARC-topology-derives-after-the-inventory §2](ARC-topology-derives-after-the-inventory.md): the
  topology reads the devices the inventory derived in the same unit of work. That holds in a unit
  of work of the derivation as it holds in one of the batch.
- A crash between the commit of a batch and its derivation leaves observations without results.
  The rejected alternative of API-sqlite-transaction-per-batch, a mark of a pending scope, is the
  way back. Its cost there was state the repository and the core agree on. Here that cost buys the
  order of Q-5.

This ADR supersedes both ADRs, since clause 4 of the one and clause 2 of the other no longer hold.
Their other clauses carry over, and pruning and the schema keep the marks too. One record so states
the unit of work in which a derivation reads and writes its state. Where each old clause went, for
the move of its citations at the acceptance:

- [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md): clauses 1 to 3 stay
  clauses 1 to 3. Clause 4 becomes clauses 4 and 5, clause 5 becomes 6, 6 becomes 7, 7 becomes 8,
  and 8 becomes 9.
- [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md): clauses
  1 to 5 become clauses 10 to 14. Clause 6 becomes clause 15, with its sub-clauses in 8 and 9.

## Decision

We will derive the scope of a run once at the end of each wave, not once per batch of its jobs.

**The store.**

1. Only the crate `adapter-sqlite` may depend on rusqlite. It must enable the feature `bundled`
   and must not link a SQLite of the host.
2. The adapter must call SQLite synchronously. It must not depend on an async runtime or an async
   SQLite crate.
3. The adapter must send every write through one connection, held behind a lock. No second
   connection of the process may write.
4. The repository port must take a batch alone as one unit of work.
   - The repository must commit the stored observations and a mark on each scope they belong to
     together.
   - A batch that stores no observation must mark no scope.
   - A failure of the append must leave the repository as it was before the batch.
5. The repository port must take the derivation of one scope as one unit of work of its own.
   - The core hands the repository the derivation as a synchronous callback.
   - Inside the unit, the core reads every stored observation of the scope and returns the results
     of each derive scope.
   - The repository must commit the replaced results and the removal of the scope's mark together.
   - A failure of a read or of the callback must leave the results and the mark as they were.
6. Every adapter of the repository must give the guarantees of clauses 4 and 5. The memory adapter
   gives them too.
7. The adapter must stamp each stored observation with the time of its transaction, from a clock
   the caller of the adapter supplies.
8. Pruning must delete each stored observation whose stamp is older than the retention.
   - Pruning must keep the latest stored state of each subject and kind in each scope, however
     old.
   - Pruning must delete no result and no mark.
   - The retention must default to 90 days. `app` must take a different one from its
     configuration.
   - Pruning is a method of the adapter that `app` calls. It is not a port of the core.
9. The adapter must create its tables when it opens a database without them. It must record the
   version of its schema in the database. It must refuse to open a database whose schema version
   it does not know.
   - A step to a new schema version must carry the results and the marks over.

**The derive input.**

10. The derive input of `core-app` must carry, beside the scope and its observations, the results
    the same module last committed for the same derive scope.
    - The results are empty for a derive scope without committed results.
11. The core must read the earlier results inside the unit of work of the derivation.
    - The core must read them through the view of the store that the repository hands the
      derivation.
12. The repository must return the earlier results of a derive scope as it last committed them.
    - A unit of work that failed must leave the earlier results as they were before it.
    - Every adapter of the repository must give this guarantee. The contract tests of `core-app`
      must hold it.
13. A domain module may derive from its earlier results as well as from the observations. It still
    must not use I/O, a clock, or randomness.
14. A domain module must derive the same results from the same observations and the same earlier
    results.
15. An adapter must not delete or rebuild the results of a derive scope. It may only replace them
    in the unit of work of a derivation.

**When the core derives.**

16. The batch of a run's job must be stored by clause 4 alone. Its intake must not derive.
17. At the end of each wave, the run must derive its scope once by clause 5, where the scope is
    marked.
    - The end of a wave is when every job of the wave has returned.
    - The derivation must commit before the planner yields the next wave.
    - A wave that stored nothing must not derive.
18. A run must report itself completed only after the derivation of its last wave has returned.
    - A derivation that failed must stand in the run's status as a failure of the server.
    - Its scope stays marked.
19. Every batch that does not come from a run's job must be stored and derived at once.
    - Its intake must derive its scope by clause 5 before it returns.
    - That derivation covers every observation of the scope, a running wave's included.
20. A query of devices or links must return the results as last committed. Nothing derives at the
    time of a query.
21. `app` must derive each marked scope after it opens the repository, before it serves a request
    or starts a run.

**Out of scope:**

- a derivation that reads less than a whole scope, by the subjects a batch changed. The
  Consequences name it as the next step if a whole scope grows too slow;
- the exact signatures of the two units of work, of the intake a run uses, and of the step at the
  end of a wave;
- the form in which a run's status names a failed derivation;
- how a run's status or the REST API shows that a scope is marked;
- a re-derivation of all scopes after a change of a module's rules;
- a PostgreSQL adapter, which the next load test decides;
- the bridge from an async adapter to a repository write, which
  [ARC-synchronous-core §4](ARC-synchronous-core.md) decides.

## Latitude

- Whether the mark is a flag per scope, a counter, or the identifier of the last observation
  stored. No ADR, as long as clauses 4 and 5 hold.
- Whether the step at the end of a wave is a function of the runner that `app` calls, or part of
  `Runner::next`. No ADR, as long as clause 17 holds and
  [ARC-synchronous-core §5](ARC-synchronous-core.md) does.
- Whether the intake of a run is a second method of the observation intake or a port of its own.
  No ADR.
- Whether reads go through a second, read-only connection in WAL mode. No ADR.
- Whether the one writer is a lock around the connection or a dedicated thread with a channel.
  No ADR, as long as clause 3 holds.
- The tables, the indexes, and the encoding of a subject as a key. No ADR.
- The journal mode and the synchronous setting of SQLite. Configuration, no ADR.
- Whether the earlier results are the whole `Derived` value or a part a module names. No ADR.
- Whether an adapter stores the earlier results in the table it lists devices from or in a table
  of its own. No ADR, as long as clause 12 holds.

## Alternatives considered

- **Per batch, as today** — each batch reads and derives its whole scope inside its own unit of
  work. Nothing is ever older than the last batch, but a run costs n²/2: 119 h for 50,000 devices
  by the measurements, against Q-5's 4 h.
- **Incremental by subject** — the core derives only the subjects a batch changed, and what
  depends on them. That gives a batch a cost independent of the scope. But a merge of devices, a
  link between two of them, and a link set by hand read across the scope. Each module would have
  to name what a change reaches, against its earlier results, which changes both modules and the
  derive input. It is the step after this one, if a single derivation of a scope grows too slow.
- **Derive per run** — the core derives a run's scope once, after its last wave. Its cost is one
  derivation per run, against at most 17 per wave. But nothing the run found shows before it
  completes, which takes up to 4 h at the design target. Per wave, the results of a run over a
  range alone are the same, and a run that follows neighbours shows each wave as it ends.
- **A debounce timer** — the core derives a scope once no batch has arrived for some time, or at
  most every so often. It brings a clock into when a result exists, against Q-6. Under a steady
  intake it either never fires or needs a second bound. A completed run then says nothing about
  its results, against Q-3.
- **Derive every N batches** — bounds the work by a count that no part of a run names. A run's end
  needs a derivation anyway, and N is a setting to tune against each network.
- **Buffer a wave's batches in memory, and append them at the wave's end** — one transaction per
  wave, and no mark. A crash loses what the wave observed, the buffer of a range of 50,000 grows
  with it, and `Runner::run_job` would change, which the agent harness keeps from unattended work.
- **Derive outside the lock, on a snapshot** — the workers would not wait on the derivation. It
  needs a second connection that writes or a merge of results, against clause 3, and each batch
  still derives its whole scope.
- **A PostgreSQL adapter** — it would parallelise the writes, but each batch would still derive
  its whole scope. It changes the constant, not the order.
- **No decision** — the load test fails by a factor of about 30, and the run of 50,000 devices is
  not made.

The alternatives of API-sqlite-transaction-per-batch on the store carry over as they stood: sqlx
with SQLite, rusqlite on the SQLite of the host, diesel, a retention by the time a source observed,
and PostgreSQL before the load test. Those of ARC-derivers-read-their-earlier-results on the
identity of a device carry over too.

## Sources / Prior art

- Ticket 12 of snmp-discovery, `docs/plan/snmp-discovery/12-load-test.md` on the branch
  `ticket/snmp-discovery/12-load-test`, its sections *Measurements* and *Where the time goes*.
- The code as of this proposal: `Core::submit` and `Core::derive` in
  `crates/core-app/src/core.rs`, `Runner` and `Gate` in `crates/core-app/src/run.rs`, `drive` in
  `crates/app/src/run.rs`, `take_in` in `crates/adapter-rest/src/routes.rs`, and `hops` in
  `crates/mod-discovery/src/lib.rs`.
- The Sources of API-sqlite-transaction-per-batch, as they stood: rusqlite 0.44.0, libsqlite3-sys
  0.41.0 with SQLite 3.55.0 bundled, and the SQLite documentation on one writer, atomic commit,
  and `PRAGMA user_version`. They were not checked again for this proposal.
- The Sources of ARC-derivers-read-their-earlier-results, as they stood.
- A deferred refresh of derived data, as in a materialized view refreshed on demand, and a mark of
  work pending in the same transaction as the data, are common practice. Both are recalled, not
  verified for this proposal. No external source was consulted.

## Consequences

- Positive: a run of n devices costs n appends and at most 17 derivations of its scope, so its cost
  grows with n, which serves Q-5. One derivation of 5,000 devices costs, by the measurements, about
  1.7 s, and of 50,000 about 17 s, if it grows linearly. That is an extrapolation, not a
  measurement.
- Positive: an append holds the lock only to store, so the workers of a run wait on the store for
  less time.
- Positive: a crash loses no observation and leaves no scope underived for longer than the next
  start of `app`, which serves Q-3.
- Positive: when a derivation runs follows from the steps of a run, so tests decide it without a
  clock, which serves Q-6.
- Negative / trade-offs: during a wave, the devices and links of its scope are those of the wave
  before. A device the wave queried is not listed until the wave ends.
- Negative / trade-offs: a correction or a link set by hand derives its whole scope at once, about
  17 s at the design target if linear. The REST request waits that long.
- Negative / trade-offs: the repository keeps the marks as state of its own, which both adapters,
  the schema of `adapter-sqlite`, and the contract tests carry.
- Negative / trade-offs: the port, the intake, the runner, the driver, and the start of `app` change
  together.
- Follow-ups: the load test again at 5,000 and 50,000 devices, which decides whether SQLite holds.
- Follow-ups: a derivation by the subjects a batch changed, if one derivation of a scope grows
  too slow for a correction by hand.
- Follow-ups: how the REST API shows that a scope is marked.

## Enforcement

- The contract tests of `core-app`, which both adapters run, cite this ADR with
  `Verifies: API-derive-per-wave`:
  - an append without a derivation stores the batch, marks its scope, and leaves the results as
    they were (clauses 4, 6, and 20);
  - an append that stores nothing marks no scope (clause 4);
  - a derivation replaces the results of the scope and removes its mark (clauses 5 and 6);
  - a derivation that fails leaves the results and the mark as they were (clauses 5, 6, and 12);
  - a derivation reads the results the same module last committed for the same derive scope
    (clauses 10 to 12).
- The tests of `adapter-sqlite` cite this ADR:
  - the restart test, which reopens the same database file and finds a scope still marked
    (clauses 4 and 9);
  - the pruning tests at the default and at a configured retention, with a supplied clock. They
    leave the results and the marks (clauses 7 and 8);
  - a test that refuses a database of an unknown schema version (clause 9).
- The architecture test fails on a crate other than `adapter-sqlite` that depends on rusqlite, and
  on rusqlite without the feature `bundled` (clause 1). It cites this ADR.
- The tests of the runner in `core-app`, with the memory adapter and a deriver that counts its
  calls, cite this ADR. They decide the order of Q-5:
  - a run of many jobs in one wave derives its scope once, at the wave's end (clauses 16 and 17);
  - a run of three waves derives at most three times, and each derivation commits before the next
    wave is planned (clause 17);
  - a second run that stores nothing derives nothing (clause 17);
  - when a run reports itself completed, the devices hold every observation of the run (clause 18);
  - a derivation that fails stands in the run's status, and the scope stays marked (clause 18).
- A test of `core-app` cites this ADR: a batch submitted outside a run is listed in the devices or
  links when its intake returns (clause 19).
- A test of `app` cites this ADR: a database with a marked scope is derived when `app` opens it,
  before the first request (clause 21).
- The tests of `mod-inventory` that derive from generated observations and earlier results cite
  this ADR:
  - a device keeps its identifier after its founding observations are gone (clause 13);
  - the same observations derived twice from empty earlier results give the same identifiers
    (clause 14).
- The load test of `scripts/load-test.sh`, run by hand, measures the run against Q-5. It decides
  nothing in CI.

**Not mechanically decidable:** clause 3, because the number of connections that write is a
property of the code at run time. Clause 15 beyond pruning, because a schema migration that drops
the results is code not yet written. Review holds both.
