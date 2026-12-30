# Ticket: The load test reports a process that wrote its line and ended as not started

<!-- Filed on 2026-12-30 from the backlog entry
     the-load-test-reports-a-process-that-wrote-its-line-and-ended-as-not-started, by the
     maintainer's mini triage of that evening (a quick win), without a spec. The review of ticket
     04 of triage-2026-12-30 found it (finding 2). The line numbers stand here as on 13270a70. -->

## What to build

`wait_line` of `scripts/load-test.sh` (`:171-182`) waits for the first line of a log that matches
a pattern, while the process that writes the log runs. Each round reads the log first (`:176`)
and looks at the process second (`:178`). Where the process writes the line and ends between the
`grep` and the `kill -0`, `wait_line` returns 1, though the line was written. The load test then
fails with the wrong first line, each followed by the log:

- "the simulator did not start: …" (`:189-190`);
- "scout did not start: …" (`:207-208`);
- "no prune after run <n> was logged: …" (`:284-286`).

A `scout serve` or a simulator that logs its line and ends at once meets it. The session makes
`wait_line` read the log once more after `kill -0` finds the process ended, before it returns 1,
so a line written before the end is returned. What stays: `wait_line` returns 1 when the process
ended without the line, and when the time ran out; the messages of the three callers; and every
case of the self-test.

**Order against G-11.** This ticket lands before ticket 08 of
docs/plan/vlans-aggregates-and-spanning-tree/, which runs this script at 50,000 devices and reads
its report, and the first line of its failure where it fails; the maintainer decided that order on
2026-12-30. Ticket 08 does not name this ticket as its blocker, so the dispatcher holds the order.

## Acceptance criteria

- [ ] Given a stub whose process writes the line `wait_line` waits for and ends between the read
  of the log and the look at the process, when the load test runs on the stubs, then its output
  holds the line that follows that wait, `==> scout serves` after the wait for `scout` or the
  `serving` line after the wait for the simulator, and no "did not start". A new case of
  `scripts/test-load-test.sh` decides it, and the case forces that order rather than hoping for
  it: a case whose result depends on timing is flaky, which
  [`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) calls a defect.
- [ ] Given the new case, when it runs against `scripts/load-test.sh` as it stands on the base,
  then it fails: the run is seen to fail before the fix.
- [ ] Given a stub of the simulator that ends without writing its line, when the load test runs
  on the stubs, then it exits 1 with "the simulator did not start", and not 124, the bound of
  `run` (`:154-164` of the self-test): the wait for the simulator lasts 600 s, so a wait that
  went on would meet that bound. A second new case of `scripts/test-load-test.sh` pins it; it
  passes on the base and after the fix, and the hand-off names it as a pin.
- [ ] Given the change, when `sed -n '1,/^set -uo pipefail/p' scripts/test-load-test.sh` runs,
  then the header names what the new cases decide beside the others.
- [ ] Given the change, when `git diff --stat <base> -- ':!scripts/load-test.sh'
  ':!scripts/test-load-test.sh'` runs, then it prints nothing but the deletion of this ticket.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, the declared checks
  "Load test self-test" and "Own ShellCheck" of `nuc.toml` among them.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `scripts/load-test.sh`, `wait_line` (`:171-182`) and its callers (`:189`, `:207`,
  `:284`); `scripts/test-load-test.sh`, its header (`:1-35`), the stubs that `root` writes
  (`:101-152`), `run` (`:154-164`), and the case `ended` (`:289-296`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each.
- The golden path: ticket 04 of triage-2026-12-30 (ca30a7de and the work that closed it), whose
  stub of `scout` waits for the start of the run before it ends (`STUB_SCOUT_ENDS`, `:112-116` of
  the self-test), so that its case `ended` holds under load.
- The seam: the self-test's run of the load test on the stubs, with the stubs first on `PATH`
  (`:160-161`). One way to force the order is a stub on that `PATH` that answers the first read of
  the log for the pattern as empty once the stub process wrote the line and ended, and hands every
  other call to the real tool; the session may choose another that forces it as well.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new case of the self-test decides criterion 1, its run against the base criterion 2, and the
  pin criterion 3. The reading of its header decides criterion 4, `git diff` criterion 5, and the
  gate criterion 6. No run of the load test beyond the stubs is needed, and the session starts
  none.
- The scope is one function of one script and its self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as the new case red after the fix, a case of the self-test that fails or
  turns flaky, a wait that returns where the process ended without its line, or a line outside the
  two scripts. The revert undoes it. The new case, red on the base and green after, and the green
  self-test prove it right.
- Stop: the session writes what it found here and hands off where no case forces the order without
  timing; where the fix would need a change under `crates/`, a new log line, or a run of the load
  test beyond the stubs; or where the checks stay red after three attempts.
