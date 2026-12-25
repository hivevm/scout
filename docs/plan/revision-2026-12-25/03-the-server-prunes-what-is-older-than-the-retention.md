# Ticket: The server prunes the changes older than the retention

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery. Its user
     story 16 reads: "changes kept for 90 days by default, adjustable, so that the store does not
     grow without bound". Ticket 02 of the spec built `prune` and decided it "when pruning runs";
     no ticket decided who runs it. `docs/ARCHITECTURE.md` has said "Nothing calls it on a
     schedule yet" since the revision of 2026-12-23 (2), and the two revisions since filed nothing
     for it. At 5fcdd0d, `App::prune` is called by tests alone (`crates/app/tests/sqlite.rs`), and
     `scout serve` reads `retention_days` from its configuration and never uses it. So the spec
     closes with its story 16 unmet in operation. -->

## What to build

A server that runs keeps its changes for the configured retention and no longer: the changes
older than it are pruned without a human calling anything. Today `App::prune` deletes them, and
nothing calls it.

How the server decides when to prune is question 1 of the revision of 2026-12-25. The
recommendation, which the criteria below assume: the server prunes once each time a run
completes. The repository grows only through runs and corrections by hand, so a prune at the end
of each run bounds it with no timer and no clock beyond the one the store already passes in. A
failed prune is logged, without a value of an observation, and fails nothing of the run.

## Acceptance criteria

- [ ] Given a server whose store holds a change older than its retention, when a run completes,
      then that change is gone, and the lists in force of its subject stay as `App::prune` keeps
      them.
- [ ] Given a retention of 30 days in the configuration of `scout serve`, when a run completes,
      then a change 31 days old by the clock the test passes in is gone and one 29 days old
      stays.
- [ ] Given a prune that fails, when a run completes, then the run's status reads completed, as
      without the prune, and the failure is logged once.
- [ ] Given the change, when `docs/ARCHITECTURE.md` is read, then it no longer says that nothing
      calls `App::prune`, and it says when the server prunes.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `crates/app/src/lib.rs` (`App::prune`, `App::open`), `crates/app/src/run.rs` (the
  `Driver` and `drive`), `crates/app/src/serve.rs` (`retention_days`), `crates/app/tests/`,
  `docs/ARCHITECTURE.md` (the section *How it runs*).
- ARC-synchronous-core, its clauses on the threads of `app`; API-lists-in-force-by-order (what a
  prune keeps); API-derive-per-wave (the store's one writer).
- The tests of `prune` in `crates/app/tests/sqlite.rs`, which pass a clock in.
- `docs/CONVENTIONS.md`, "A test decides by what it sees, never by the clock".
- The user story 16 of the closed spec snmp-discovery, `git show
  5fcdd0d:docs/plan/snmp-discovery/spec.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human, until the maintainer has answered question 1 of the revision of 2026-12-25: when
the server prunes is his choice, and the criteria follow the recommendation. Once he has chosen,
the ticket may run unattended under NUC-large-work-is-planned §10:

- Tests through `App` with a clock passed in decide criteria 1 to 3, and the reading of the
  overview and the checks criteria 4 and 5.
- The scope is the driver of the runs and its wiring; a wrong result costs one revert.
- A prune deletes stored observations, but it stores, encrypts, and hands out no credential, so
  DEV-agent-harness-of-three §11 does not keep it from unattended work. It counts as one ticket
  under the cap of three.
- A wrong result shows as a list in force lost, which the tests of `prune` and of the lists in
  force catch, or as a run that fails for its prune, which criterion 3 catches.
- Stop: the session writes what it found here and hands off in any of these cases:
  - the prune would need a second writer beside the store's one writer;
  - a run would wait on its prune before its status reads completed, and no test can show it
    does not;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
