# A cut test of the LLDP tables fails its earlier steps under load

**Observed:** On 2026-12-31, the unmutated baseline of `scripts/report-mutants.sh --by-hand` on the
branch of ticket 02 of `vlans-aggregates-and-spanning-tree` failed one test:
`an_lldp_management_address_table_cut_off_makes_the_lldp_list_incomplete` of
`crates/adapter-snmp/tests/neighbours.rs`. It expects one failure, of the step `lldp`. The batch
held three, of `components`, `interfaces`, and `lldp`, each "no answer within the timeout". The
host ran other sessions' builds then, at a load average of about 25. The same test passed in two
runs of `nuc gate` on that branch an hour before, and in the run of cargo-mutants before it, so it
is flaky, not broken. The branch changes none of the steps that failed.

The test queries its agent with a timeout of 300 ms and no retry (`dispatch_stalled_under`), for
every request of the query, not only for the stalled table. A request of an earlier step that
waits longer than that on a loaded host is cut off as the stalled table is. The other cut tests of
the adapter (`forwarding.rs`, `vlans.rs`, `bridge_ports.rs`, `resolution.rs`) query with the same
settings, so each may fail so too. Read from the code and the one failed run; not reproduced.

**Where:** `dispatch_stalled_under` in `crates/adapter-snmp/tests/neighbours.rs`, and the helpers
of the same settings in the other test files of `crates/adapter-snmp/tests/`; the timeout of the
collector's `Settings`.
