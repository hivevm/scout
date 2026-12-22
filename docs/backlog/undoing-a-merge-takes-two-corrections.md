# Undoing a merge whose side had no identifier of its own takes two corrections

**Observed:** Since ticket 15, a correction by hand names identifiers, or devices by their fixed
identifiers or aliases. A side that joined a device before it was ever seen alone has no fixed
identifier of its own. The first correction must therefore name that side by its identifiers, as
in ticket 03; it splits the side off, and the inventory hands it an identifier, such as `S~2`.
Only a second correction can then name both devices, so that the split lasts after a move. The
two corrections carry different subjects, so both stay in force. One correction that does both
would need a way to name a side the inventory has not named yet. The maintainer accepted this as
a known limit on 2026-12-22.

Related: a merge by hand that names devices records the identifiers of its sides in
`Merge::held` and `Merge::joined`. It names none, so both are empty, and the device holds a merge
with no sides; every other merge has two (`assert_every_merge_has_two_sides` in the tests of
`mod-inventory`). `Merge` has no field for devices. The operator undoes such a merge by a split of
the same devices under the same subject, as `inventory.correction/1` states. The second review of
ticket 15 found this by reading (lesser finding 4).

**Where:** `schema/scout/inventory/correction/v1/correction.proto`; `Merge` in
`crates/core-model/src/device.rs`; the merge by hand in `crates/mod-inventory/src/identity.rs`;
the corrections the API of ticket 06 writes.
