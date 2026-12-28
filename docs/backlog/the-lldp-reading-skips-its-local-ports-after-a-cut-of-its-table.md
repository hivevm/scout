# The LLDP reading skips its local ports after a cut of its table

**Observed:** Where `lldpRemTable` is cut off, the LLDP reading asks neither `lldpLocPortTable`
nor `lldpRemManAddrTable`, so that a device that stopped answering costs no further wait of the
timeout. The neighbours of the rows read before the cut then carry a local port with its number
only, without its identifier and description, and no management address. The forwarding reading
does the other: it maps the rows read before a cut of its table and keeps the cut, by clause 9 of
API-forwarding-and-resolution-entries ("must map each bridge port"), as decided in the review of
ticket 01 of the spec endpoints-from-mac-and-arp-tables. The review of ticket 01 (round 2) found
the difference.

The list stays incomplete by the cut either way. A fix decides whether the LLDP reading follows
the forwarding reading and asks the local ports after a cut, at the cost of the wait, or whether
the difference stands and the code says why.

**Where:** `Query::lldp` in `crates/adapter-snmp/src/neighbours.rs`, beside `Query::forwarding`
in `crates/adapter-snmp/src/forwarding.rs`.
