# A device founded at a mapped address is not found by a neighbour announcing it

**Observed:** a run whose starting range is written in IPv4-mapped form, such as
`::ffff:192.0.2.20`, asks the device at that address as written. The SNMP adapter and the
collector name the subject of its reports `address:::ffff:192.0.2.20`, so the device holds that
identifier. Since ticket 01 of the spec neighbour-reports, `neighbour_ids` in `mod-topology` reads
a neighbour's management address in its canonical form, as `address:192.0.2.20`. `Lookup` in
`core-model` finds a device by the value of an identifier as written. So a neighbour that
announces `::ffff:192.0.2.20` or `192.0.2.20`, and no other identifier the device holds, no longer
finds the device and gets a placeholder `address:192.0.2.20`. It found the device before that
ticket where it announced the mapped form.

Ticket 07 of the revision of 2026-12-25 founds no new such device, since a range then holds its
ends in canonical form. A device founded before it keeps its identifier (clause 14 of
API-devices-merge-by-identifier-strength), and no stored observation is rewritten. Review round 1
of ticket 01 (#88), lesser finding 5, found it on 2026-12-25; the design revision of that spec
read it again in the code, ran no probe, and no device has shown it. Whether such a device is
found once asked again at its IPv4 address was not read.

A fix decides where the canonical form is read for a stored identifier: in `Lookup`, at the
intake of a report, or not at all. It touches the identifiers of the inventory and needs criteria
of its own.

**Where:** `Lookup` in `crates/core-model/src/device.rs`; `neighbour_ids` in
`crates/mod-topology/src/lib.rs`; the subject of a report in `crates/adapter-snmp/src/read.rs` and
`crates/collector/src/lib.rs`.
