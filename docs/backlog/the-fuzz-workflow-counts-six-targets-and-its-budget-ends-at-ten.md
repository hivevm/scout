# The fuzz workflow counts six targets, and its budget ends at ten

**Observed:** The comment above `timeout-minutes` in `.github/workflows/fuzz.yml` says "Six
targets of ten minutes each, and the build before them". Ticket 01 of the spec
endpoints-from-mac-and-arp-tables added `snmp_forwarding`, the seventh target, so the comment is
stale. The ticket names no `.github/` path, so the review of ticket 01 sent the comment here.

The budget is the larger part. The workflow runs each target that `cargo fuzz list` gives for
`-max_total_time=600`, one after another. Clause 16 of API-forwarding-and-resolution-entries asks
for a target for each reading of clauses 8 to 12, its maps included, and further tickets of that
spec bring them, such as ticket 04 for Q-BRIDGE-MIB's table. Ten targets of ten minutes take
100 minutes before the build, which is the job's whole `timeout-minutes: 100`. The job is then
cancelled during the last target, and the run reports no result for the targets left.

A fix corrects the comment and either raises `timeout-minutes` with the count of targets or
shortens the time of each target, for example as a budget divided by the count that
`cargo fuzz list` gives.

**Where:** the job `fuzz` in `.github/workflows/fuzz.yml` (its comment, `timeout-minutes`, and
`-max_total_time`); the targets in `crates/fuzz/fuzz_targets/`.
