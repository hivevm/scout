# The test of size holds no ranges that share one address, and no three in a chain

**Observed:** Two edits to `size` survive the whole suite of `core-app`, the cases that ticket 02
of revision-2026-12-26 added included. The review of that ticket found them; the ticket asked
only for the cases across the IPv4-mapped block. The suite of the workspace catches both, in
the tests of `app`: the start of a run holds each start range within the allowed ranges by
`size`. So the mutants sensor, which tests a mutant by the whole workspace, reports neither.

- The overlap test `range.first() <= last.last()` changed to `<`: two ranges that share exactly
  one address count it twice. `10.0.0.0`–`10.0.0.9` with `10.0.0.9`–`10.0.0.18` yields 20, not
  19. The existing case of neighbours touches without sharing an address. Four tests of
  `crates/app/tests/rest.rs` that start a run over a scope of one address fail under it, with
  422 for 202.
- `reach = Some(range)` changed to `reach = reach.or(Some(range))`: the reach never advances, so
  a third range that overlaps the second counts whole. `10.0.0.0`–`10.0.0.9`,
  `10.0.0.5`–`10.0.0.14`, and `10.0.0.12`–`10.0.0.20` yield 24, not 21. No case has three
  ranges. `start_ranges_outside_the_allowed_ranges_are_refused_with_the_range` of
  `crates/app/tests/run.rs` fails under it, with 422 for 202.

A third edit, `range.last() <= last.last()` changed to `<`, is equivalent, and the suite of the
workspace passes under it. Two IPv4 cases in `ranges_count_each_address_once`, one for each
edit, decide both in the test of `size` itself.

**Where:** `size` in `crates/core-app/src/core.rs`, its overlap test and its assignment of
`reach`; the test `ranges_count_each_address_once` in the same file; the start of a run in
`crates/core-app/src/run.rs`, which calls `size`.
