# A CDP device port of the long form resolves to no interface

**Observed:** The SNMP adapter types `cdpCacheDevicePort` as `interface-name` (ticket 09).
CISCO-CDP-MIB says the value is "typically" that of `ifName`, but many devices send the long form,
such as `GigabitEthernet0/2`, which matches `ifDescr`, not `ifName`. `mod-topology` resolves an
`interface-name` against the interface names of the neighbour alone, so such a port resolves to
no interface and keeps its reported name. The link then does not meet the same port that the
neighbour's own LLDP or interface list names. The review of ticket 09 found it; the dispatcher
kept the type `interface-name` on 2026-12-23 and sent the match to the backlog.

A fix in `mod-topology` matches an `interface-name` that names no interface against the
interfaces' descriptions (`inventory.interface/1` `description`, which holds `ifDescr`), when
exactly one interface has that description.

**Where:** `resolve` in `crates/mod-topology/src/port.rs`; the CDP port in
`crates/adapter-snmp/src/neighbours.rs`.
