# A device's vendor is listed by its enterprise number

**Observed:** The run against the real Zyxel GS1915-26HPv2 of ticket 13 of `snmp-discovery`
(2026-12-24) listed the device with the vendor `890`, the enterprise number of Zyxel under
`1.3.6.1.4.1`, and an empty model. The device has no ENTITY-MIB (R1), so no component names a
model either. A reader of the API sees a number where a vendor's name is expected.

A fix maps the enterprise numbers of the vendors in view to their names, keeping the number for
one it does not know, and may take a model from `sysDescr` or `sysObjectID` where no component
names one.

**Where:** `enterprise` in `crates/mod-inventory/src/sighting.rs`; the device's `vendor` and
`model` in `crates/mod-inventory/src/output.rs`.
