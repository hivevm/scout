# The prune after run 2 of the load test took fourteen times that after run 1

**Observed:** In the load test of Q-5 on 2026-12-30 (`LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh
--devices 50000`, on the tree of `main` at 513e1d70, the merge of the last ticket of the plan
load-2026-12-30), the prune after run 1 took 802.7 ms and the prune after run 2 11,305.1 ms, though
run 2 stored no observation and the database did not grow. Q-5 passed: run 1 took 1,441.6 s of its
four hours, and that duration leaves the prune out. Smaller runs of the same day scatter both ways:
from 1,000 to 10,000 devices the prune after run 2 took between 0.1 and 14 times that after run 1.
Nobody found why the prune after run 2 at 50,000 took so long; a single run does not tell a cause
from the load of the machine.

The load test of ticket 08 of vlans-aggregates-and-spanning-tree on 2026-12-31, with the same
setting on the tree of `main` at 637bc512, scattered the other way: the prune after run 1 took
11,246.8 ms and that after run 2 3,447.9 ms. Q-5 passed again, run 1 in 2,022.1 s, over 3,250,000
observations against 2,400,000.

The load test of ticket 04 of proto-snmp-on-the-async-snmp-release on 2027-01-01, with the
same setting on the tree of `main` at 56a4fd92, the reader built on async-snmp 0.20.2,
scattered little: the prune after run 1 took 5,813.0 ms and that after run 2 5,324.6 ms.
Q-5 passed again, run 1 in 1,641.1 s, over 3,250,000 observations.

**Where:** the prune after a run, `prune_then_derive` in `crates/app/src/run.rs`, and the store's
`prune` in `crates/adapter-sqlite/src/lib.rs`.
