# No test counts ranges that overlap across the IPv4-mapped block

**Observed:** Since ticket 01 of mapped-addresses, a range of IPv6 across the IPv4-mapped block
`::ffff:0:0/96` skips it, and `AddressRange::size` counts what `addresses` yields. `size` of
`core-app` counts two ranges that overlap by the range from the end of the earlier one to the end of
the later one, less 1. That stays right while an end is never in the block, which `new` keeps. The
review of ticket 01 held `size` against the count of the union for five sets of ranges that overlap
across the block, and each agreed. No test in the tree decides it, and the file lies outside that
ticket.

A case in `ranges_count_each_address_once` with two ranges that overlap across the block pins it.

**Where:** `size` and its test `ranges_count_each_address_once` in `crates/core-app/src/core.rs`;
`AddressRange::size` in `crates/core-model/src/scope.rs`.
