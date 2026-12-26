# No test counts ranges that share one address, or three that overlap in a chain

**Observed:** Two edits to `size` survive the whole suite of `core-app`, the cases that ticket 02
of revision-2026-12-26 added included. The review of that ticket found them; the ticket asked
only for the cases across the IPv4-mapped block.

- The overlap test `range.first() <= last.last()` changed to `<`: two ranges that share exactly
  one address count it twice. `10.0.0.0`–`10.0.0.9` with `10.0.0.9`–`10.0.0.18` yields 20, not
  19. The existing case of neighbours touches without sharing an address.
- `reach = Some(range)` changed to `reach = reach.or(Some(range))`: the reach never advances, so
  a third range that overlaps the second counts whole. `10.0.0.0`–`10.0.0.9`,
  `10.0.0.5`–`10.0.0.14`, and `10.0.0.12`–`10.0.0.20` yield 24, not 21. No case has three
  ranges.

The review tried a third edit, `range.last() <= last.last()` changed to `<`, which is
equivalent. It did not run the suites of the other crates against these edits, and did not run
cargo-mutants over `size`. Two IPv4 cases in `ranges_count_each_address_once`, one for each edit,
close it.

**Where:** `size` in `crates/core-app/src/core.rs`, its overlap test and its assignment of
`reach`; the test `ranges_count_each_address_once` in the same file.
