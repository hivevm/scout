# An object identifier with a leading dot counts as another

**Observed:** Since ticket 06 of revision-2026-12-24, `core_model::object_id::enterprise` reads
one leading dot as without it. So `.1.3.6.1.4.1.890.1` and `1.3.6.1.4.1.890.1` give the same
enterprise number, the same vendor, and the same serial prefix. The inventory still compares and
writes the object identifier as text. So two sightings at one address, one with the dot and one
without, disagree in their object identifiers. A device known by weak identifiers alone is then
not recognized by the address it was asked at (`holder_for`). The device id carries the
identifier as it came, in its `/object=…` part, so the two forms give two ids. The review of
ticket 06 found it; the ticket asked for the number alone.

A fix reads the object identifier in one form where the inventory takes it, or compares the two
forms as one in `objects_agree` and writes one form into the device id.

**Where:** `objects_agree` in `crates/mod-inventory/src/identity.rs`; the `/object=…` part of the
device id in `crates/mod-inventory/src/output.rs`.
