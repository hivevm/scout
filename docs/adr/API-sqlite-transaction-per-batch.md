# API-sqlite-transaction-per-batch: The repository is SQLite through rusqlite, bundled and synchronous, with one writer that commits each batch with its derived results in one transaction

- **Status:** ⚪ superseded by API-derive-per-wave
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/adapter-sqlite/`, the Repository port of `crates/core-app/`, `crates/adapter-memory/`, the wiring of the repository in `crates/app/`, every crate that adds rusqlite

## Context

The feature spec of snmp-discovery decides the store in its section *Storage*: SQLite, embedded,
behind the repository port, with one writer. Changes are written in batches, an unchanged state is
not stored again, and changes are kept 90 days, adjustable. Should the load test fail, a
PostgreSQL adapter follows as its own work. It leaves the SQLite crate and the write path to this
ADR.

The forces:

- [ARC-synchronous-core](ARC-synchronous-core.md) makes every port synchronous. SQLite is
  synchronous, so the adapter needs no bridge.
- [ARC-ports-and-adapters](ARC-ports-and-adapters.md) puts one technology in one `adapter-*`
  crate. Its contract test, which every adapter of one port passes, comes with the second
  adapter. This is the second adapter of the repository.
- **Q-3** (trustworthy results): the golden path appends a batch, then derives each scope it
  changed, in separate calls. A derivation that fails after the append leaves the observations
  stored and the results stale. A resubmitted batch then changes nothing, since its states equal
  the stored ones, and so derives nothing. The device stays missing until another change reaches
  its scope.
- **Q-5** (scalability): a run over 50,000 devices writes many batches. One writer serializes
  them. SQLite itself allows one writer at a time.
- **Q-6** (offline testability): the adapter is tested against a temporary database file, with no
  server.

The maintainer chose on 2026-12-22 rusqlite with SQLite bundled, called synchronously. The ticket
left open whether the adapter commits the append and the replaced results together, or whether the
core redoes a failed derivation. This ADR proposes the first.

## Decision

We will keep the repository in a bundled SQLite through rusqlite, with one synchronous writer
that commits each batch and its results together.

1. Only the crate `adapter-sqlite` may depend on rusqlite. It must enable the feature `bundled`
   and must not link a SQLite of the host.
2. The adapter must call SQLite synchronously. It must not depend on an async runtime or an async
   SQLite crate.
3. The adapter must send every write through one connection, held behind a lock. No second
   connection of the process may write.
4. The repository port must take a batch and its derivation as one unit of work.
   - The core hands the repository the derivation as a synchronous callback.
   - Inside the unit, the core reads the observations of each changed scope and returns the
     results of each derive scope.
   - The repository must commit the stored observations and the replaced results together.
   - A failure of the append, of a read, or of the callback must leave the repository as it was
     before the batch.
5. Every adapter of the repository must give the guarantee of clause 4. The memory adapter gives
   it too.
6. The adapter must stamp each stored observation with the time of its transaction, from a clock
   the caller of the adapter supplies.
7. Pruning must delete each stored observation whose stamp is older than the retention.
   - Pruning must keep the latest stored state of each subject and kind in each scope, however
     old.
   - The retention must default to 90 days. `app` must take a different one from its
     configuration.
   - Pruning is a method of the adapter that `app` calls. It is not a port of the core.
8. The adapter must create its tables when it opens a database without them. It must record the
   version of its schema in the database. It must refuse to open a database whose schema version
   it does not know.

**Out of scope:**

- the exact signature of the unit of work in the port;
- where the shared repository tests live, which the implementation picks within
  ARC-ports-and-adapters;
- when `app` runs pruning, and the form of its configuration;
- a PostgreSQL adapter, which follows the load test as its own work;
- the bridge from an async adapter to a repository write, which ARC-synchronous-core §4 decides.

## Latitude

- Whether reads go through a second, read-only connection in WAL mode. No ADR.
- Whether the one writer is a lock around the connection or a dedicated thread with a channel.
  No ADR, as long as clause 3 holds.
- The tables, the indexes, and the encoding of a subject as a key. No ADR.
- The journal mode and the synchronous setting of SQLite. Configuration, no ADR.

## Alternatives considered

- **The core redoes a failed derivation** — the repository marks each changed scope as pending
  in the append's transaction and clears the mark once every domain module derived it, and the
  core derives each pending scope with the next batch. It keeps the port as it is, but adds state
  the repository and the core must agree on, and a stale scope recovers only when the next batch
  reaches the store.
- **The core derives every scope of a batch, changed or not** — a resubmitted batch heals the
  gap. Each batch then costs a derivation even when nothing changed, against Q-5, and the results
  stay stale until someone resubmits.
- **Separate calls, as on the golden path** — the gap of Q-3 stays.
- **sqlx with SQLite** — an async crate. It brings a runtime into the adapter of a store that is
  synchronous, and every core call would cross a bridge.
- **rusqlite on the SQLite of the host** — the version would differ between the Dev Container, CI,
  and a deployment. The bundled amalgamation pins it and needs only a C compiler, which the Dev
  Container has.
- **diesel** — a synchronous ORM with migrations and a query builder. Its macros and its surface
  exceed four tables and a handful of queries.
- **Retention by the time a source observed** — the envelope's `observed_at_ms`. The core does not
  require it, and a source's clock may be wrong. The retention is how long the store keeps a
  change, so the store's own clock measures it.
- **PostgreSQL now** — a server to run and to test against, against Q-6. The spec takes it up only
  if the load test fails.

## Sources / Prior art

- rusqlite 0.44.0, MIT, MSRV 1.89 — <https://crates.io/crates/rusqlite>;
  `Connection` is `Send` but not `Sync`, and `unchecked_transaction` opens a transaction from
  `&Connection` — <https://docs.rs/rusqlite/0.44.0/rusqlite/struct.Connection.html>, and its
  source.
- libsqlite3-sys 0.41.0, MIT, whose feature `bundled` compiles the SQLite 3.55.0 amalgamation, as
  its `sqlite3/sqlite3.h` states.
- SQLite is in the public domain — <https://sqlite.org/copyright.html>.
- SQLite allows one writer at any instant — <https://sqlite.org/whentouse.html>.
- A transaction commits atomically or not at all — <https://sqlite.org/atomiccommit.html>.
- `PRAGMA user_version` holds a version the application sets —
  <https://sqlite.org/pragma.html#pragma_user_version>.
- The feature spec of snmp-discovery, its sections *Storage* and *Testing decisions*.

## Consequences

- Positive: a failed derivation rolls the batch back, so a resubmitted batch is stored and derived
  anew. No stale scope outlives a failure, which serves Q-3.
- Positive: the adapter needs no runtime and no bridge, and its tests open a temporary file, which
  serves Q-6.
- Positive: the bundled SQLite is the same everywhere the workspace builds.
- Negative / trade-offs: the port changes, so `core-app` and the memory adapter change with this
  adapter.
- Negative / trade-offs: the writer holds its transaction while the domain modules derive. Intake
  waits for the slowest derivation of a batch, and reads wait while they share the writer's
  connection. The load test measures it against Q-5.
- Negative / trade-offs: the build compiles the SQLite amalgamation, which costs build time and a
  C compiler.
- Follow-ups: the place of the shared repository tests, which both adapters run.
- Follow-ups: when `app` runs pruning, once it runs as a service.
- Follow-ups: the PostgreSQL adapter, should the load test fail.

## Enforcement

- The tests of `adapter-sqlite` cite this ADR with `Verifies: API-sqlite-transaction-per-batch`:
  - the restart test, which reopens the same database file (clause 8);
  - the shared repository tests, run against both adapters (clauses 4 and 5);
  - a test whose derivation fails after the append and whose resubmitted batch is stored and
    derived (clauses 4 and 5);
  - the pruning tests at the default and at a configured retention, with a supplied clock
    (clauses 6 and 7);
  - a test that refuses a database of an unknown schema version (clause 8).
- The architecture test fails on a crate other than `adapter-sqlite` that depends on rusqlite, and
  on rusqlite without the feature `bundled` (clause 1). It cites this ADR as well.
- The architecture test of ARC-synchronous-core fails on an async runtime other than tokio
  (clause 2, in part).

**Not mechanically decidable:** clause 3, because the number of connections that write is a
property of the code at run time. Review holds it.
