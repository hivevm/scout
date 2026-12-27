# The protocol and vendor case reads one vendor a line and no single-quoted protobuf string

**Observed:** Ticket 05 of triage-2026-12-27 taught the protocol and vendor case of
`crates/app/tests/architecture.rs` to read glued names, `build.rs`, `schema/`, and `VENDORS`. Its
review and hand-off left four gaps the case does not find. The maintainer's second triage of
2026-12-27 made the first two, a vendor name written as one lower case word and a short name with
a version letter, ticket 02 of `triage-2026-12-27b`. These two stay here:

- `vendor_violations` reads the first string literal of a line of `VENDORS`. Two vendors on one
  line hide the second, and a vendor whose name is a constant, not a string literal, is not read.
  rustfmt keeps the table one vendor a line today.
- `strip` knows Rust's quoting, not protobuf's single-quoted strings. A `//` inside a
  single-quoted string of a `.proto` file hides the rest of its line. No schema holds one today.

**Where:** `vendor_violations` and `strip` in `crates/app/tests/architecture.rs`.
