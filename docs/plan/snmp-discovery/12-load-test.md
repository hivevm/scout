# Ticket: Load test — 50,000 simulated devices within four hours

## What to build

A simulator binary of the workspace answers SNMP for many devices with recorded and generated
data, LLDP neighbours included. A load test runs one full run over 50,000 simulated devices
against the SQLite repository and reports the duration, the write rate, and the size of the
database. It runs by hand or on a schedule, not before every push.

## Acceptance criteria

- [ ] Given 50,000 simulated devices, when one run covers them, then it completes within four
      hours, about 3.5 devices per second.
- [ ] The report names the duration, the devices per second, the observations stored, and the
      size of the database.
- [ ] Given a second run without changes, then the database grows by no stored observation but
      the run records.
- [ ] If the first criterion fails, the session writes the measurements here and stops; a
      PostgreSQL adapter is then its own work, decided by the maintainer.

## Read first

- Touches: `crates/simulator/`, `crates/app/`, `scripts/`, `.github/workflows/`
- Specification Q-5; OPS-dev-container clause 7 (the simulator is a binary, not a container).
- The spec's section *Storage*.
- Seam: the wired binary against the simulator.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

with the human — its result decides whether SQLite holds or a PostgreSQL adapter follows, which
is the maintainer's call.

## Where it stands (2026-12-24)

Stopped at criterion 4: the first criterion fails by far, so this ticket stays open for the
maintainer's decision. The simulator (`crates/simulator/`) and `scripts/load-test.sh` are built;
criteria 2 and 3 hold. The run state stays in memory as it is today, and nothing was changed for
speed (maintainer, 2026-12-24).
No workflow under `.github/workflows/` runs it on a schedule: one run of 5,000 devices takes over an
hour on 24 cores, and its numbers decide nothing until the maintainer has decided on the derivation
below; it runs by hand, as `# On instruction:` in `scripts/check-all.sh` says.

### Measurements

`scripts/load-test.sh --devices <n>` on the Dev Container: 24 cores, 30 GB of memory, release
build, the SQLite database on the overlay file system of the container. Seed 1, defaults of
`scout serve` but `snmp_port`, the v2c community `FAKE_public`. Each device answers with the
system group, four interfaces, and four LLDP neighbours (a ring and a chord), 13 observations per
device. The duration is from the `POST /runs` to the poll that sees the run completed, polled
every 0.5 s.

| Devices | Run 1 (s) | Devices/s | Run 2 (s) | Observations | Database (bytes) | Growth run 1 → 2 |
|--------:|----------:|----------:|----------:|-------------:|-----------------:|-----------------:|
|      20 |       0.7 |     26.14 |       0.5 |          260 |          311,296 | 0 observations, 0 bytes |
|   1,000 |     178.6 |      5.59 |       1.0 |       13,000 |        9,613,312 | 0 observations, 0 bytes |
|   5,000 |   4,269.2 |      1.17 |       1.0 |       65,000 |       48,820,224 | 0 observations, 0 bytes |

- Every target was done, none failed; the API listed 5,000 devices and 10,000 links after each run
  of 5,000.
- Five times the devices took 23.9 times as long: the time of run 1 grows with the square of the
  devices (exponent 1.97 between 1,000 and 5,000).
- Extrapolated to 50,000 devices, run 1 takes about 427,000 s (119 h) by the square, and 42,700 s
  (11.9 h) even by a straight line. Q-5 asks for 14,400 s (4 h). The run of 50,000 was not made.
- Run 2, in which nothing changed, took 1 s for 5,000 devices, about 4,500 devices per second, and
  stored nothing: the "run records" of criterion 3 are none, as the run state lives in memory.
- `scout serve` used about one core throughout run 1 of 5,000 (53 min of CPU in 61 min), and held
  a resident set of about 4.5 GB in its last 15 minutes, steady; the simulator used 7 s of CPU.
  The resident set was not sampled earlier, nor in the run of 1,000.

### Where the time goes

No profiler is installed in the Dev Container (no perf, gdb, or valgrind), so this is read from
the code and the numbers, not from a profile.

- The query path is not the cost: run 2 queries every device by SNMP through the collector and the
  runner, as run 1 does, and takes 1 s for 5,000.
- The cost is the derivation on a batch that changes something. `Core::submit` of
  `crates/core-app/src/core.rs` hands each job's batch to `Repository::append` with `Core::derive`,
  which reads every stored observation of the scope (`stored.observations` with the scope alone),
  and runs each deriver over the whole scope, whose results the repository then writes. The k-th
  device of run 1 so costs work in proportion to the k devices before it, and a run of n devices
  costs n²/2 of it.
- The repository holds its one connection under a mutex for the whole append, derivation
  included, so the 32 workers of the run wait on it one after the other: one core.
- A PostgreSQL adapter behind the same port would still read and derive the whole scope per batch.
  What would change the order is how the core derives (by the subjects a batch changed, or once
  per wave or per run, rather than per batch), which
  ARC-derivers-read-their-earlier-results (now API-derive-per-wave) and
  the intake decide, not the store. That is the maintainer's call, and outside this ticket's
  limits.
