# A filter of devices or of observations reads every row

**Observed:** The SQLite adapter writes the filters of `devices` and of `observations` as
`?n IS NULL OR column = ?n`. The term `?n IS NULL` is one no index serves, so SQLite takes no
index for the whole `OR` and reads every row of the table. `observations_by_scope` and
`devices_by_id` cost on every write, but a filter by a scope or an identifier never reads them.
The review of ticket 16 found the same form in the new filter of `links`; that branch fixed
`links` alone, because `devices` and `observations` predate it. It costs time on a large
database, not correctness: each filter returns the right rows.

A fix builds each `WHERE` from the fields the filter sets, as `matches` in
`crates/adapter-sqlite/src/topology.rs` does, with a test that asserts the plan of
`EXPLAIN QUERY PLAN` names the index. The alias of a device filter reads
`device_aliases_by_alias` through an `EXISTS`, and its plan needs the same check.

**Where:** `MATCHES` and `devices` in `crates/adapter-sqlite/src/lib.rs`, and the statement of
`observations` there (`WHERE ?1 IS NULL OR scope = ?1`).
