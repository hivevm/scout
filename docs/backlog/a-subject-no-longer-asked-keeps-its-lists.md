# A subject no longer asked keeps its last lists for ever

**Observed:** Since ticket 14, `mod-inventory` keeps the components, interfaces, and listed
addresses of a device per subject, and a complete list replaces only the earlier list of its own
subject. The SNMP subject is the asked address with the engine ID, so one device asked at two
addresses is two subjects. Nothing ends a subject's lists. Where a stack asked at A lists S1, S2,
S3, its management address then moves to B, and S3 is later replaced by S4, subject B lists S1,
S2, S4 while subject A keeps S1, S2, S3, and the device lists S3 for good. G-17 is not met for a
device that was renumbered, or whose second address left the ranges. For addresses it is a
regression against the earlier "the latest listing wins". The review of ticket 14 found it; the
dispatcher kept per-subject keying on 2026-12-23, for the maintainer to overturn.

There is no cheap rule. A device-wide "the latest complete list wins" is wrong where two subjects
show different views, and the repository stores neither a subject's silence nor an unchanged
answer, so the two cannot be told apart. A candidate: a subject's lists end when the device no
longer holds the asked address, as another subject's complete address list shows.

**Where:** `in_force` in `crates/mod-inventory/src/output.rs` (the lists per subject); the test
`a_complete_list_replaces_only_the_list_of_its_own_subject` in `crates/mod-inventory/tests/lists.rs`
pins today's behaviour and changes with the fix.

**Since ticket 17**, the same holds for silence
([API-lists-in-force-by-order](../adr/API-lists-in-force-by-order.md)). `mod-topology`
counts a device silent where the failure list in force of every one of its subjects says the
target did not answer. An address no longer asked keeps its last list, so a device that once
answered there never turns silent, and its links never turn stale. The remedy that ends a
subject's lists ends this one too. The failure lists now store each change of a subject between
answering and silence, which the remedy may read. The place is `silent` in
`crates/mod-topology/src/lib.rs`.

**Since API-lists-in-force-by-order**, which leaves this entry open (*Out of scope*), every
domain module selects its lists in force through `core_model::lists::in_force`, by a key it gives.
A rule that ends a subject's lists filters the observations or the keys it hands that function,
in `mod-inventory` and in the rule of silence alike
([API-lists-in-force-by-order](../adr/API-lists-in-force-by-order.md)).
