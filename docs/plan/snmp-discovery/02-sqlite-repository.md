# Ticket: Observations kept in SQLite, with batched writes and retention

## What to build

The repository port gets its SQLite adapter. Observations survive a restart. A batch is written
in one transaction by one writer, and an observation whose state equals the last stored state of
the same subject and kind is not stored again. Changes older than the retention, 90 days by
default and adjustable, are pruned. Derived results are replaced per derive scope. An ADR records
the SQLite crate and the write path before the code.

The maintainer chose on 2026-12-22, for the ADR to record: rusqlite with SQLite bundled, called
synchronously, as ARC-synchronous-core asks.

The core stores a batch, then derives. If the derivation fails after the append, a resubmitted
batch changes nothing and derives nothing, so the device stays missing. The SQLite adapter commits
the append and the replaced results together, or the core redoes a failed derivation; a test shows
which.

## Acceptance criteria

- [ ] Given a stored batch, when the application restarts on the same database file, then the
      inquiry lists the same devices.
- [ ] Given a stored observation, when an observation of the same subject, kind, and payload
      arrives later, then no new row is stored and the change list of the batch is empty.
- [ ] Given changes 91 days old and the default retention, when pruning runs, then they are gone
      and the latest state of each subject is kept.
- [ ] Given a retention of 30 days in the configuration, when pruning runs, then changes older
      than 30 days are gone.
- [ ] Given a derive scope with earlier results, when new results replace them, then only the new
      results remain for that scope and the others are untouched.
- [ ] The SQLite adapter passes the same repository tests as the memory adapter of the golden
      path.

## Read first

- Touches: `crates/adapter-sqlite/` (new), `crates/core-app/` (the repository port and `Core`),
  `crates/adapter-memory/` (the unit of work and its shared tests), `crates/app/`, `Cargo.toml`,
  `Cargo.lock`, `docs/adr/`, `docs/ARCHITECTURE.md`; `deny.toml` only if cargo-deny refuses a
  licence of the new crates
- Glossary: Observation, Run, Scope.
- The golden path in `docs/ARCHITECTURE.md`; the spec's section *Storage*.
- Seam: the repository port, the memory adapter's tests run against SQLite.

## Blocked by

- docs/plan/snmp-discovery/01-golden-path.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one adapter crate and its wiring, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong result shows in the repository tests and the restart test, and the shared repository
  tests prove it right;
- stop: the ADR is written and waits for the maintainer before the code; past three failing
  attempts at one criterion, the session writes its state here and hands off.

## State

Stopped at the ADR, as the *Mode* says. Nothing is implemented yet.

- The ADR is [API-sqlite-transaction-per-batch](../../adr/API-sqlite-transaction-per-batch.md),
  proposed in commit 868cefc on this branch. It waits for the maintainer before any code.
- It records the maintainer's choice: rusqlite 0.44.0 with the feature `bundled`, which compiles
  SQLite 3.55.0 from libsqlite3-sys 0.41.0, both MIT, called synchronously.
- It proposes for the open question of the ticket: the adapter commits the append and the
  replaced results together. The maintainer's review decides it. The core redoing a failed
  derivation stands under *Alternatives considered*.

What the review of the ADR has to settle, found while writing it:

- **The port changes.** `Repository::append` and `replace_derived` are separate calls today, so
  no adapter can commit both together alone. Clause 4 needs a unit of work in the port of
  `core-app`, which the core fills through a synchronous callback. `core-app` and
  `adapter-memory` change with this ticket. The *Touches* above now names both.
- **Retention by the store's stamp,** not by the envelope's `observed_at_ms`. The envelope does not
  require that field, and a source's clock may be wrong. The adapter takes a clock, so the tests of
  91 and 30 days set it.
- **A schema version** in `PRAGMA user_version`, checked on open (clause 8). The spec does not ask
  for it. It is cheap now and costly to add once databases exist.
- **The writer holds its transaction while the domain modules derive.** Intake waits for the
  slowest derivation of a batch. Ticket 12 measures it.

For the implementing session:

- The shared repository tests sit in `crates/adapter-memory/tests/repository.rs`. Both adapters
  must run them. ARC-ports-and-adapters names three kinds of crate and no test-support crate, so
  the first candidate is a `contract` module of `core-app` behind a feature that only the
  adapters' dev-dependencies enable. Check it against the architecture test before choosing.
- The architecture test in `crates/app/tests/architecture.rs` gains the rule of clause 1: only
  `adapter-sqlite` depends on rusqlite, and with `bundled`.
- rusqlite's `Connection` is `Send` but not `Sync`, and the port is `Send + Sync`. A `Mutex`
  around the one connection gives both, and `unchecked_transaction` opens a transaction from
  `&Connection`.
- `deny.toml` sets `all-features = true` for the graph. Run `cargo deny check` early.
- Ticket 03 runs in parallel and also touches `crates/app/`. Rebase before the hand-off.
