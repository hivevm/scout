# The wait for a run of the load test goes on after `scout` ended

**Observed:** the loop of `run` in `scripts/load-test.sh` that waits for a run tries a failed
`GET /runs/<id>` again every 0.5 s until the run's deadline, five hours or
`LOAD_TEST_RUN_DEADLINE_S`. Where `scout serve` has ended, curl fails at once (exit 7, no
connection), and the loop prints the error of `call`, curl's line and its own, at each try, until
the deadline fires. The loop never looks at `scout_pid`, which `wait_line` already reads for the
line of the prune. So a server that crashed costs the whole deadline and a stream of errors,
where the load test could fail at once with what the server logged.

The behaviour predates the ticket that set a limit on each call: the command substitution
swallowed the `exit` of `fail` before it too. It is read in the code, not run. That ticket's
criteria did not ask for it, and a session must not widen its ticket
(NUC-large-work-is-planned §6).

**Where:** the loop of `run` in `scripts/load-test.sh`, after `call GET "/runs/$id"`. Found by
the review of ticket 02 of load-2026-12-30 (its finding 8), recorded as the review asked.
