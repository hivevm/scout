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

- Touches: `crates/adapter-sqlite/`, `crates/app/`, `Cargo.toml`, `deny.toml`, `docs/adr/`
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
