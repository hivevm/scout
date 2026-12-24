# Ticket: The report of the mutants sensor stands on the pull request, not only in its log

<!-- Filed by the design revision of 2026-12-24, a check to write. Evidence: #55 merged with 39
     surviving mutants that nobody read, as #56 found; #66 merged after the CI job that runs the
     sensor was cancelled at its timeout, so no report of it existed (#67). The duty to read the
     report before a merge stands nowhere in the tree; the dispatcher keeps it in its own memory.
     OPS-mutants-on-the-diff §4 asks the sensor to report each survivor; its clause 7 asks the
     hand-off to give each a reason. Both read a report that today stands only in the log of the
     job. The maintainer chose the job summary on 2026-12-24 (question 2 (a)). -->

## What to build

Whoever merges a pull request that changes `crates/` sees the counts of the mutants sensor and
each survivor on the pull request's checks, without opening the log of the job. The CI job puts
the sensor's report, its counts, its survivors, and the line that says the bound ended the run,
into the summary of the job that GitHub shows on the run. The sensor still fails nothing
(OPS-mutants-on-the-diff §5). The host's name for the summary stays in the host adapter
(NUC-host-is-an-adapter): the sensor writes its report to the file that the environment
variable `MUTANTS_REPORT_FILE` names, as it reads its bound from `MUTANTS_BOUND_SECONDS`, and
`.github/workflows/checks.yml` sets that variable to the summary file. `scripts/check-all.sh`
passes the variable through unchanged.

## Acceptance criteria

- [ ] Given `MUTANTS_REPORT_FILE` names a file, when the sensor runs on a diff with a
      surviving mutant, then the file holds the counts tested, caught, survived, timed out, and
      unviable, and the survivor by its file, line, and replacement; the self-test
      `scripts/test-sensor-mutants.sh` decides it on its fixture crate.
- [ ] Given the same, when the bound ends the run, then the file holds the line that names the
      bound and the counts so far.
- [ ] Given the same, when the diff changes no Rust source, or the sensor does not run in this
      run, then the file says so in one line.
- [ ] Given `MUTANTS_REPORT_FILE` unset or empty, when the sensor runs, then it writes no file
      and its output is as before.
- [ ] Given the tree, when `scripts/test-sensor-mutants.sh` runs, then a case of it reads
      `.github/workflows/checks.yml` and finds that the step that runs `scripts/check-all.sh` sets
      `MUTANTS_REPORT_FILE` to `$GITHUB_STEP_SUMMARY`, and a case finds that no file under
      `scripts/` outside `scripts/host/github/` names `GITHUB_STEP_SUMMARY`; each case is seen to
      fail on a copy of the workflow without the setting, and on a copy of a script that names it.

## Read first

- Touches: `scripts/sensor-mutants.sh`, `scripts/test-sensor-mutants.sh`,
  `.github/workflows/checks.yml`, `scripts/check-all.sh` (its line of the mutants sensor)
- OPS-mutants-on-the-diff, NUC-host-is-an-adapter, NUC-checks-are-bash.
- `docs/CONVENTIONS.md`, "A check's cases are a table" and "A test decides by what it sees, never
  by the clock".
- GitHub's documentation of the job summary, read before the step is written; the session cites
  it with the date it read it.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10. The maintainer chose on 2026-12-24 a report in
the job summary that fails nothing, not a gate (question 2 (a) of the revision of 2026-12-24), so
no ADR is needed.

- Each criterion is decided by a case of the sensor's self-test, as listed; criterion 5 by a case
  that reads the workflow file.
- The scope is one sensor, its self-test, and one step of the workflow; a wrong result costs one
  revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work: the sensor
  and the workflow store, encrypt, and hand out no credential. It counts as one ticket under the
  cap of three.
- A wrong result shows as a summary that is missing or empty on the pull request of the ticket
  itself; the revert undoes it. The self-test's cases, each seen to fail before the change, and
  the pull request's own run, with its summary, prove it right.
- Stop: the session writes what it found here and hands off in any of these cases:
  - the summary cannot be written without the host's name in a script outside the adapter;
  - the report would have to fail the job, which would make it a gate;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
