# A runner stopped by TERM took 30 s or more under load, in the nested run of its self-test

**Observed:** On 2026-12-24, one run of `scripts/check-all.sh` on the branch of ticket 03 of
`revision-2026-12-23b` reported *Normalize tree self-test* failed, in 1 of its 30 cases: "FAIL:
test-check-all.sh passes after a cycle of the real tree", within it "FAIL: a runner stopped by
TERM stops its checks rather than waiting for them to end", 1 of 100 cases. That assertion is
`test "$took" -lt 30` of `stopped` in `scripts/test-check-all.sh`: the stubbed runner took 30 s or
more to return after its TERM. The other assertions of the case held: it exited 143, it had
started a check, the check that cleans up had done so, and no check outlived it. The same case
passed in the same run of *Check runner self-test*, which runs `scripts/test-check-all.sh`
directly. The load average of the machine stood at 120 while several worktrees ran their checks.
The branch changed no script. A bound on wall time that a loaded machine breaks is a flaky test,
and a flaky test is a defect
([`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done)), so nobody may re-run it
until green. Whoever takes this up finds what the runner waits for after the TERM, under the
nested run of `scripts/test-normalize-tree.sh`, and whether the bound of 30 s decides "stops
rather than waits" or only the speed of the machine.

**Observed again:** On 2026-12-24, one run of `scripts/check-all.sh` on the branch of ticket 06 of
`revision-2026-12-24` reported *Check runner self-test* failed with the same assertion, 1 of 100
cases, in the direct run of `scripts/test-check-all.sh` this time, at a load average of 29 that
rose to 75 within a minute. The branch changed no script. So the bound breaks outside the nested
run as well.

**Where:** `stopped` in `scripts/test-check-all.sh`, run by `scripts/test-normalize-tree.sh`
after a cycle of the real tree, run by `scripts/check-all.sh`.

Drafted: 2026-12-24
