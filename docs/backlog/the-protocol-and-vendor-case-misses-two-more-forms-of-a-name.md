# The protocol and vendor case misses two more forms of a name

**Observed:** Ticket 02 of triage-2026-12-27b taught the protocol and vendor case of
`crates/app/tests/architecture.rs` to find a vendor name of several words written as one lower
case word, such as `dlink`, and a short name with a version letter behind it, such as `cdpv2`.
Its review and hand-off left two forms the case still does not find:

- A joined name that is no whole word part: `tplinks`, and `TPlink`, which splits into `t` and
  `plink`. The joined match finds a name only as a whole word part, so `dlinkSwitch` is found
  and these are not.
- A short name with a version letter and no digit behind it: `CDPv` and `HPv`. The version rule
  splits off a `v` or `V` only before a digit. The case
  `a_v_that_no_digit_follows_is_no_version_letter` pins that `hpvalue` names nothing, and a fix
  keeps it.

Ticket 02 did not take them up: its criteria ask for the forms of its two points, and a session
must not widen its ticket (NUC-large-work-is-planned §6). Both lie in the one file that ticket
allowed.

**Where:** `words` and `names` in `crates/app/tests/architecture.rs`.
