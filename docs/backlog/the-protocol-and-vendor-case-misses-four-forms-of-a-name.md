# The protocol and vendor case misses four forms of a name

**Observed:** Ticket 05 of triage-2026-12-27 taught the protocol and vendor case of
`crates/app/tests/architecture.rs` to read glued names, `build.rs`, `schema/`, and `VENDORS`. Its
review and hand-off left four gaps the case does not find, each as it held on `origin/main`
before the ticket or as the ticket's rule leaves it:

- A vendor name of several words written as one lower case word: `dlink`, `tplink`, `Dlink`, and
  `extremenetworks`. `DLink`, `TPLink`, and `ExtremeNetworks` are found. A crate or module name
  such as `tplink` is a likely form.
- A short name with a version letter behind it: `cdpv2`, `CDPv2`, and `HPv2`. The split gives
  `cdpv` and `2`; `cd`, `pv`, and `2`; and `h`, `pv`, and `2`. A short name with a digit directly
  behind it, such as `cdp2`, is found.
- `vendor_violations` reads the first string literal of a line of `VENDORS`. Two vendors on one
  line hide the second, and a vendor whose name is a constant, not a string literal, is not read.
  rustfmt keeps the table one vendor a line today.
- `strip` knows Rust's quoting, not protobuf's single-quoted strings. A `//` inside a
  single-quoted string of a `.proto` file hides the rest of its line. No schema holds one today.

Ticket 05 did not take them up: its criteria ask for the five forms of its criterion 1, and a
session must not widen its ticket (NUC-large-work-is-planned §6). All four lie in the one file
that its criterion 5 allows.

**Where:** `words`, `names`, `vendor_violations`, and `strip` in
`crates/app/tests/architecture.rs`.
