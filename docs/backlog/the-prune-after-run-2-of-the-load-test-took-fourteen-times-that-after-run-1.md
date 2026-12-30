# The prune after run 2 of the load test took fourteen times that after run 1

**Observed:** In the load test of Q-5 on 2026-12-30 (`LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh
--devices 50000`, on the tree of `main` at 513e1d70, the merge of the last ticket of the plan
load-2026-12-30), the prune after run 1 took 802.7 ms and the prune after run 2 11,305.1 ms, though
run 2 stored no observation and the database did not grow. Q-5 passed: run 1 took 1,441.6 s of its
four hours, and that duration leaves the prune out. Smaller runs of the same day scatter both ways:
from 1,000 to 10,000 devices the prune after run 2 took between 0.1 and 14 times that after run 1.
Nobody found why the prune after run 2 at 50,000 took so long; a single run does not tell a cause
from the load of the machine.

**Where:** the prune after a run, `prune_then_derive` in `crates/app/src/run.rs`, and the store's
`prune` in `crates/adapter-sqlite/src/lib.rs`.
