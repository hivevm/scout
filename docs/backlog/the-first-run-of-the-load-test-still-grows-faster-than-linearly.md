# The first run of the load test still grows faster than linearly

**Observed:** After ticket 01 of docs/plan/load-2026-12-30/ made the identity rules linear, run 1
of the load test (`LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh`) took 177.9 s at 5,000 devices
and 420.9 s at 10,000 (x2.37). The part of run 1 beyond run 2, which holds the derivation and the
storing of new observations, grew from 30.4 s to 139.1 s (x4.6), while `identity::assign` took
under half a second at 10,000. So another step of run 1 still grows faster than linearly. The
search before that ticket measured the topology's `add_placed` and `finish` at x10.6 and
`moves::record` at x4.1 per doubling; nobody measured them after it. An extrapolation of run 1 to
50,000 devices from these two points is not reliable.

**Where:** the derivation of run 1, likely `crates/mod-topology/src/lib.rs` (`Built::add_placed`,
`finish`) and `crates/mod-topology/src/moves.rs` (`record`); see the entry
`docs/backlog/the-topology-scans-every-link-for-each-placed-link.md`.
