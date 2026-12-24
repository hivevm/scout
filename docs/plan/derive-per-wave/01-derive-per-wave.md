# Ticket: A run derives its scope once per wave

## What to build

A run of `scout serve` derives its scope once at the end of each wave instead of once per batch
of its jobs, as API-derive-per-wave decides. The intake of a run's job stores the batch and marks
its scope. `Runner::next` derives the marked scope before it plans the next wave, and a run
reports itself completed only after the derivation of its last wave has returned. A batch that
does not come from a run's job is still stored and derived at once. `scout serve` derives each
marked scope when it opens the repository, and fails its start where that derivation fails.

The load test of ticket 12 of `snmp-discovery` measured 71 minutes for 5,000 devices, growing
with the square of the device count. After this ticket, the time of a run grows with the number
of devices alone.

## Acceptance criteria

Each test cites `Verifies: API-derive-per-wave`, as the ADR's *Enforcement* lists them.

- [ ] Given an append without a derivation, when it stores a batch, then the scope is marked and
      the results are as they were; an append that stores nothing marks no scope. In the contract
      tests of `core-app`, which both adapters run.
- [ ] Given a marked scope, when it is derived, then its results are replaced and its mark goes;
      when the derivation fails, then results and mark stay as they were. Contract tests.
- [ ] Given a run of many jobs in one wave, when the wave ends, then the scope is derived once;
      given three waves, then at most three derivations, each committed before the next wave is
      planned. Runner tests with the memory adapter and a deriver that counts its calls.
- [ ] Given a second run that stores nothing, then it derives nothing; given a derivation that
      failed, then the next wave derives the scope though it stored nothing, and the run's status
      names the failure as a failure of the server. Runner tests.
- [ ] Given a run that reports itself completed, then the devices hold every observation of the
      run. Runner test.
- [ ] Given a batch submitted outside a run, when its intake returns, then it is listed in the
      devices or links. Test of `core-app`.
- [ ] Given a SQLite database with a marked scope, when `scout serve` opens it, then the scope is
      derived before the first request; and when that derivation fails, the start fails. A test
      of `app`.
- [ ] Given a reopened SQLite database, then the restart test of `adapter-sqlite` finds a scope
      still marked; the schema step for the marks raises the schema version, and a database of an
      unknown version is refused. The step leaves the table of sealed credentials as it is.
- [ ] Given a marked scope, when devices or links are queried, then the results are those last
      committed and no derivation runs. A runner or contract test with a deriver that counts its
      calls.
- [ ] The comments and `docs/ARCHITECTURE.md` passages that cite API-derive-per-wave for what the
      code did per batch (`crates/core-app/src/ports.rs` near line 82, `docs/ARCHITECTURE.md` near
      lines 61 and 86 to 88) say what the code now does.

## Read first

- Touches: `crates/core-app/src/core.rs`, `crates/core-app/src/run.rs` (`Runner::take_in`,
  `Runner::next`, `Runner::finish`, the run state), `crates/core-app/src/ports.rs`, the contract
  tests of `core-app`, `crates/adapter-sqlite/`, `crates/adapter-memory/`,
  `crates/app/src/` (the start of `scout serve`), `docs/ARCHITECTURE.md`
- ADRs: API-derive-per-wave (all of it; its clause map in *Context* names where the old clauses
  went), ARC-topology-derives-after-the-inventory, ARC-synchronous-core,
  ARC-collector-between-core-and-protocols.
- Golden path: `crates/app/tests/golden_path.rs`.
- Seam: the runner tests of `core-app` and the contract tests both adapters run.
- Demo: `scripts/load-test.sh` at 1,000 devices before and after, the numbers in the hand-off. The
  run over 50,000 stays with ticket 12 of `snmp-discovery`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides each criterion, as listed. The last one, on comments and documents, is decided by
  `scripts/check-docs.sh` and the review.
- Isolated: the change sits behind the repository port, the runner, and the start of `scout serve`.
  A wrong result costs one revert of its merge, since the schema step only adds a table.
- Nothing kept with the human: the ADR forces no change to `Runner::query`, `Runner::run_job`,
  `Gate`, the keyring and credential module of `core-app`, the sealer, `adapter-secrets-file`,
  `crates/adapter-sqlite/src/credentials.rs` and the token store of `adapter-sqlite`, or
  `Secret` and `Credential` (DEV-agent-harness-of-three §11). Each of them is out of scope, and
  the schema step leaves the tables of credentials and tokens alone. It is one ticket under the
  cap of three open tickets of DEV-agent-harness-of-three.
- Noticed and undone: a wrong result shows as a red contract, runner, or `app` test, or as a load
  test that is not faster. It is undone by reverting the merge. What proves it right: the tests of
  the criteria, and the demo at 1,000 devices.
- Stop: where a criterion needs a change to one of the functions above, or where
  `scripts/check-all.sh` is still red after three attempts at one cause, the session writes what
  it found here and hands off.
