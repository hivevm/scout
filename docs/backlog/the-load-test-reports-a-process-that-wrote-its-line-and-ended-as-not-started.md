# The load test reports a process that wrote its line and ended as not started

**Observed:** `wait_line` of `scripts/load-test.sh` reads the log first and looks at the process
second. Where a process writes the line it waits for and ends between the `grep` and the
`kill -0`, `wait_line` returns 1, though the line was written. The load test then fails with
"the simulator did not start: …", "scout did not start: …", or "no prune after run <n> was
logged: …", each with the log. A `scout serve` or a simulator that logs its line and ends at once
meets it. The cost on a real run is a wrong first line of an error that still shows the log. The
review of ticket 04 of triage-2026-12-30 found it (finding 2), where it made the self-test's case
`ended` flaky under load until its stub waited for the start of the run.

A fix reads the log once more after `kill -0` finds the process ended, before it returns 1.

**Where:** `wait_line` in `scripts/load-test.sh`.
