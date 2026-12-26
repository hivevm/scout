# A CDP device port of the long form resolves to no interface

**Observed:** The SNMP adapter types `cdpCacheDevicePort` as `interface-name` (ticket 09).
CISCO-CDP-MIB says the value is "typically" that of `ifName`, but many devices send the long form,
such as `GigabitEthernet0/2`, which matches `ifDescr`, not `ifName`. `mod-topology` resolves an
`interface-name` against the interface names of the neighbour alone, so such a port resolves to
no interface and keeps its reported name. The link then does not meet the same port that the
neighbour's own LLDP or interface list names. The review of ticket 09 found it; the dispatcher
kept the type `interface-name` on 2026-12-23 and sent the match to the backlog.

A fix needs the interface's `ifDescr` first. `inventory.interface/1` holds `ifName` in
`name`, `ifDescr` there only where `ifName` is empty, and `ifAlias` in `description`
(`interfaces` in `crates/adapter-snmp/src/read.rs`). A device with both names stores no
`ifDescr`. A fix adds a field for it, and `mod-topology` then matches an `interface-name`
that names no interface against that field, when exactly one interface holds it.

On 2026-12-25 the maintainer answered that the first CDP vendor is not near (question 4 of the
review of the plan of the spec neighbour-reports), so that spec left this entry here.

**Where:** `resolve` in `crates/mod-topology/src/port.rs`; the CDP port in
`crates/adapter-snmp/src/neighbours.rs`.
