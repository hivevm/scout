# Ticket: The load test stops when scout ends and names the derivation it times

<!-- Filed on 2026-12-30 from the backlog entries
     the-wait-for-a-run-of-the-load-test-goes-on-after-scout-ended and
     derivation-after-of-the-load-test-does-not-hold-the-derivation-of-run-1, by the maintainer's
     triage of that day (group P, Q2 answered (a)), without a spec. The review of ticket 02 of
     load-2026-12-30 found the first (its finding 8), read in the code, not run; ticket 01 of
     load-2026-12-30 found the second. The line numbers stand here as on e12adca9. -->

## What to build

Two flaws of `scripts/load-test.sh`, both in what a reader of a run of 50,000 devices sees:

- **The wait goes on after `scout` ended.** The loop of `run` that waits for a run (`:263-273`)
  tries a failed `GET /runs/<id>` again every 0.5 s until the run's deadline, five hours or
  `LOAD_TEST_RUN_DEADLINE_S`. Where `scout serve` has ended, curl fails at once (exit 7, no
  connection), and the loop prints the error of `call` at each try until the deadline fires. The
  loop never looks at `scout_pid` (set at `:203`), which `wait_line` (`:170-179`) already reads
  for the line of the prune (`:278`). So a server that crashed costs the whole deadline and a
  stream of errors.
- **"derivation after (ms)" does not hold the derivation of run 1.** The report's line (`:320`)
  reads under 0.2 ms for run 1 at every size (0.022 ms at 50,000 devices). The derivation of a
  run's last wave runs before its status reads completed: `Runner::next` calls `derive_marked`
  (`crates/core-app/src/run.rs:353`). So it sits inside "duration (s)" of the run, and the
  derivation after the prune finds nothing left to do. A reader takes the line for the cost of
  the derivation.

The session fixes both in the script, its header, and its self-test:

- **The wait.** In the loop that waits for a run, the load test fails at once where the process
  `scout_pid` has ended, with exit 1 and a message that names the run and that `scout` ended,
  followed by the tail of `scout.log`, as the failure of a prune not logged gives it (`:280`).
- **The line.** The report's line is renamed "derivation after the prune (ms)". The column of the
  labels widens so that every row of the table keeps its columns aligned. One sentence of the
  header (`:2-47`, by its paragraph on the report, `:17-20`) says that run 1's derivation, that
  of its last wave, lies inside its duration, and that the line gives the derivation after the
  prune alone.

What the maintainer decided against stays out: no new log line of the server, nothing under
`crates/`, and the line is not dropped (Q2 of the triage of 2026-12-30). Every other line of the
report, and the log lines of the server the script reads, stay.

**Order against G-11.** Ticket 08 of docs/plan/vlans-aggregates-and-spanning-tree/ runs this script
at 50,000 devices and reads this report. This ticket lands before it, as the maintainer decided on
2026-12-30. Ticket 08 does not name this ticket as its blocker, so the dispatcher holds the order.

## Acceptance criteria

- [ ] Given the stubs of `scripts/test-load-test.sh` with a `scout serve` that ends after it
  logged that it listens, and a run whose status does not read completed, when the load test
  waits for the run with a deadline of 60 s, then it exits 1, its failure names run 1 and that
  `scout` ended, and holds no "did not complete within"; and the processes it started are stopped.
- [ ] Given that new case, when it runs against the script as it stands on the base, then it
  fails: the run is seen to fail before the fix.
- [ ] Given a completed run of the stubs, when the report is printed, then it holds a line
  `derivation after the prune (ms)` with the stub's 0.034 and 78.000, holds no line that starts
  `derivation after (ms)`, and each row of its table has the same width of the label column.
- [ ] Given the change, when `sed -n '1,/^set -uo pipefail/p' scripts/load-test.sh` runs, then
  the header says that run 1's derivation lies inside its duration.
- [ ] Given the change, when `scripts/test-load-test.sh` runs, then every case passes. The two
  checks it changes, which match the line by its old name (`:187`, `:253`), change for the rename
  alone.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `scripts/load-test.sh`, `scripts/test-load-test.sh`, and the deletion of this file, and nothing
  else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/load-test.sh`: its header (`:2-47`), `wait_line` (`:168-179`), the start of
  `scout serve` (`:201-206`), the loop of `run` (`:253-278`), and the report (`:306-339`);
  `scripts/test-load-test.sh`: its header (`:1-34`), the stub `scout` (`:101-130`), `run` and
  `stopped` (`:148-170`), and the cases of the deadline (`:271-286`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact --path scripts/load-test.sh
  --path scripts/test-load-test.sh`.
- Q-5 of `docs/SPECIFICATION.md`; `Runner::next` in `crates/core-app/src/run.rs` (`:345-353`), read
  only.
- `docs/CONVENTIONS.md`: "A test decides by what it sees, never by the clock".
- The golden path: the case "a prune whose line does not come in time fails the load test" of the
  self-test, and the stub's switches such as `STUB_NO_PRUNE_LINE`.
- The seam: the self-test's cases with the stubs of cargo, curl, and the two binaries.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new case of the self-test decides criterion 1, and its run against the base criterion 2.
  The self-test decides criteria 3 and 5, `sed` criterion 4, `git diff` criterion 6, and the gate
  criterion 7. No run of the load test itself is needed, and the session starts none.
- The scope is one script and its self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a wait that still runs to its deadline after `scout` ended, a report
  whose columns do not line up, a check of the self-test changed for more than the rename, or a
  line outside the two scripts. The revert undoes it. The new case, red on the base and green
  after, and the green self-test prove it right.
- Stop: the session writes what it found here and hands off where the fix would need a change
  under `crates/`, a new log line of the server, or a run of the load test beyond the stubs; or
  where the checks stay red after three attempts.
