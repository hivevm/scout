# CDP reads only the first address of a neighbour

**Observed:** The SNMP adapter reads a CDP neighbour's management address from `cdpCacheAddress`
alone (ticket 09). CISCO-CDP-MIB holds there the first address the neighbour reports, and the
review of ticket 09 reads it as naming `cdpCtAddressTable` for the rest. A neighbour with several
addresses, for example an IPv4 and an IPv6 one, arrives with the first only, and matches its
device by fewer addresses. The review of ticket 09 noted it; the dispatcher kept the first
address on 2026-12-23 and sent the table to the backlog.

A fix reads `cdpCtAddressTable` after `cdpCacheTable` when the cache has rows, as LLDP reads its
management address table, and joins its rows by `cdpCacheIfIndex` and `cdpCacheDeviceIndex`.

On 2026-12-25 the maintainer answered that the first CDP vendor is not near (question 4 of the
review of the plan of the spec neighbour-reports), so that spec left this entry here. On
2026-12-26 the maintainer kept it here again (Q7 of step 2.1 of the plan of
neighbours-meet-their-device).

**Where:** `cdp` in `crates/adapter-snmp/src/neighbours.rs`; the columns in
`crates/adapter-snmp/src/mib.rs`.
