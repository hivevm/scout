# A renumbered subject keeps its lists until its end

**Observed:** `mod-inventory` keeps the components, interfaces, and listed addresses of a device
per subject, and a complete list replaces only the earlier list of its own subject. The SNMP
subject is the asked address with the engine ID, so one device asked at two addresses is two
subjects. Where a stack asked at A lists S1, S2, and S3, its management address then moves to B,
and S3 is later replaced by S4, the device lists S3 beside S4 until the subject of A ends. That
is one retention of the observations after A last answered, 90 days by default
([API-subject-data-ends-after-absence §34](../adr/API-subject-data-ends-after-absence.md), of the
plan `docs/plan/subject-data-lifetime/`). An address no longer asked likewise keeps its device from
turning silent until its subject ends. Two tests of `crates/app/tests/sqlite.rs` hold both bounds:
`a_renumbered_stack_lists_its_current_members_once_its_old_subject_ended` and
`an_address_no_longer_asked_stops_keeping_its_device_from_turning_silent`.

The maintainer decided on 2026-12-28 (Q6, answer 1) that absence for the bound ends a subject,
and that the evidence rule stays in the backlog until a renumbered stack hurts. The candidate: a
subject's lists end at once when another subject of the same device has a complete address list
in force that no longer holds the asked address. It needs no clock, and a renumbered device
recovers at once. It adds a second rule that ends a subject, for a gain of at most one
retention.

**Where:** `in_force` in `crates/mod-inventory/src/output.rs` (the lists per subject); `silent`
in `crates/mod-topology/src/lib.rs`; the test
`a_complete_list_replaces_only_the_list_of_its_own_subject` in
`crates/mod-inventory/tests/lists.rs`, which pins the keying per subject.
