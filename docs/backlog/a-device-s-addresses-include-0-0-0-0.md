# A device's addresses include 0.0.0.0

**Observed:** The run against the real Zyxel GS1915-26HPv2 of ticket 13 of `snmp-discovery`
(2026-12-24) listed `0.0.0.0` among the device's addresses, beside its IPv4 and IPv6 addresses.
The device reports it in its address table, probably for an interface without an address. An
address no device can be reached at is no fact about the device, and could join two devices that
both report it, were addresses ever an identifier strong enough to merge by.

A fix leaves out the unspecified addresses `0.0.0.0` and `::`, and likely loopback ones, where the
addresses of a device are read or derived.

**Where:** the address table in `crates/adapter-snmp/src/read.rs`; the addresses of a device in
`crates/mod-inventory/src/`.
