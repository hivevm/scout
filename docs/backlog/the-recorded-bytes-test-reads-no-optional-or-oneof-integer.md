# The recorded bytes test reads no optional or oneof integer

**Observed:** The test that each integer field of the recorded bytes holds a value of its own
(ticket 03 of the revision 2027-01-01) reads the integer fields from the `Debug` text of the
generated type, as `name: 3` inside the braces of their message. prost prints a proto3 `optional`
integer as `Some(3)`, and an integer of a `oneof` inside `Some(..)` too, so such a field would
pass unread and would not be compared. No schema under `schema/` holds an `optional` or a `oneof`
today. The review of ticket 03 found it (question 1 of round 1). On 2027-01-01 the maintainer kept
the reader as it is and decided that the reader learns `Some(n)` once the first schema holds an
`optional` or a `oneof` integer.

**Where:** `equal_integers` in `crates/core-model/tests/schema.rs`; the `.proto` files under
`schema/`.
