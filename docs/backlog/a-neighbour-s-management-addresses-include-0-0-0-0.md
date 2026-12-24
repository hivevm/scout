# A neighbour's management addresses include 0.0.0.0

**Observed:** The SNMP adapter leaves the unspecified and loopback addresses out of a device's own
address tables (fix of the backlog entry on a device's addresses, 2026-12-24), but not out of the
management addresses its neighbours announce by LLDP or CDP. The review of that fix found it.
`mod-discovery` makes two reports that share an address one device. So two neighbours that each
announce `0.0.0.0` beside their real address are joined: the second is never queried. And if one of
the joined addresses lies in an exclusion, both are kept out. `mod-topology` turns each management
address into an `address` identifier of the neighbour, so the two may meet as one placeholder too.

A fix leaves `0.0.0.0` and `::` out of the neighbours' management addresses where they are read.
Loopback cannot simply go there too: the devices of the simulator live on `127.0.0.0/8` and announce
such addresses, so the load test and the end-to-end tests would find no neighbour.

**Where:** the LLDP and CDP addresses in `crates/adapter-snmp/src/neighbours.rs`; `Devices::new`
and `follow` in `crates/mod-discovery/src/lib.rs`; `neighbour_ids` in
`crates/mod-topology/src/lib.rs`.
