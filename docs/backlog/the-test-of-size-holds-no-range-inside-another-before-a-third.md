# The test of size holds no range inside another before a third

**Observed:** `size` of `core-app` skips a range that lies inside the reach and keeps the
reach. With the guard of that arm, `range.last() <= last.last()`, replaced by `false`, the
whole workspace passes: the range inside counts 0 but becomes the reach, and a later range
that the wider one holds counts again. `10.0.0.0`–`10.0.0.20`, `10.0.0.2`–`10.0.0.5`, and
`10.0.0.10`–`10.0.0.15` yield 21 on `size` and 27 under that edit. No case of
`ranges_count_each_address_once` has a range inside another followed by a third. Ticket 01
of triage-2026-12-27 found it with cargo-mutants, and its review ran both numbers.

A second edit survives the suite of `core-app` alone: `&&` changed to `||` in the overlap
test, so that ranges of one family that neither overlap nor touch count as overlapping. Only
`start_ranges_outside_the_allowed_ranges_are_refused_with_the_range` of `app` catches it. No
case of `ranges_count_each_address_once` has two ranges of one family with a gap between
them.

A fix adds one case for each to `ranges_count_each_address_once`.

**Where:** `size` and `ranges_count_each_address_once` in `crates/core-app/src/core.rs`.
