# The reader found no address in the Zyxel's address table in the SNMPv3 run of 2026-12-31

**Observed:** In ticket 07 of vlans-aggregates-and-spanning-tree, the Zyxel GS1915-26HPv2 was
queried by SNMPv2c and by SNMPv3 (authNoPriv) on 2026-12-31. In the v3 run the reader found no
address in `ipAddressTable` of IP-MIB and no cut of it, so it fell back to the deprecated
`ipAddrTable`: the recording `crates/simulator/recorded/zyxel-gs1915-26hpv2.g11.v3.hex` holds one
IPv4 address at interface 1 with the prefix length of its netmask, and no IPv6 address. The v2c run,
started 17 ms earlier by the run IDs of the recordings, and both runs of 2026-12-29, which ran 137 s
apart, read `ipAddressTable`. Why the reader found no address there in that run is not known; a view
of the device that differs by user, or an answer of the device that the reader filters out, are two
readings no one checked. The hand-off of ticket 07 names the difference; its review read the
fallback from the code. No test reads the addresses of the new recordings.

**Where:** the reading of the addresses in `crates/adapter-snmp/src/read.rs`, its fallback to
`ipAddrTable`; the recording above.
