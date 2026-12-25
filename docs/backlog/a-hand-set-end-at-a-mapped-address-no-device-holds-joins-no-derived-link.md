# A hand-set end at a mapped address no device holds joins no derived link

**Observed:** a link set by hand may name an end by a placeholder of the kind `address` in
IPv4-mapped form, such as `address:::ffff:192.0.2.10`. Where no device holds the address, `end` in
`mod-topology` keeps the end as named, `EndDevice::Placeholder`, as
ARC-hand-set-links-are-corrections §4 asks. Since ticket 01 of the spec neighbour-reports, a
neighbour that announces `::ffff:192.0.2.10` gets the placeholder `address:192.0.2.10`. A
hand-set link joins a derived link only where the keys of both ends are equal. So the reports of
that neighbour do not join the correction, and the two stand side by side. Ticket 07 of the
revision of 2026-12-25 reads such an end in canonical form only to find its device, and leaves
this case out. Review round 1 of the design revision of the spec neighbour-reports found it on
2026-12-25 by reading the code; no probe was run and no device has shown it.

A fix decides whether the key of a hand-set end of the kind `address` is its canonical form,
while the end stays as named. That reads clause 4 of ARC-hand-set-links-are-corrections and needs
the maintainer's decision.

**Where:** `end` and `device_of` in `crates/mod-topology/src/by_hand.rs`; the join of a hand-set
link and a derived one in `crates/mod-topology/src/lib.rs`.
