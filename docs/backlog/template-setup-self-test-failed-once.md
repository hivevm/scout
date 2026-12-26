# The Template setup self-test failed once without explanation

**Observed:** On 2026-12-22, one run of `scripts/check-all.sh` on the branch of ticket 15
reported *Template setup self-test* failed. The cause is unknown; the test lies outside the diff
of that branch. Every later run passed it, the runs of both reviews of ticket 15 included. Its
output was not kept. A test that fails without a change is a flaky test, and a flaky test is a
defect
([`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done)),
so nobody may re-run it until green. Whoever takes this up keeps the output of the next failure
and finds what in the test depends on time, order, or the environment.

**Where:** `scripts/test-template-setup.sh`, run by `scripts/check-all.sh`.

Drafted: 2026-12-23
