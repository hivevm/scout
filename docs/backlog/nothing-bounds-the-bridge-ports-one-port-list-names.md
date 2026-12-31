# Nothing bounds the bridge ports one port list names

**Observed:** The SNMP reader sends a bridge port for each bit set in a `PortList` of a VLAN table
(ticket 02 of `vlans-aggregates-and-spanning-tree`). Nothing bounds the length of that list
beyond the size of one answer, so one row of an egress column, about 65 000 octets, names about
520 000 bridge ports, each one observation with a subject of its own copy. Every other reader of
the adapter sends one observation per row it walks. A device that answers so, by fault or by
intent, costs the collector and the inventory that much memory and work for one row. The review
of ticket 02 found it (finding 4). Read from the code, not run.

A fix bounds the bits a list may set, for instance by the largest bridge port the map names or by
a fixed limit, and fails the step `bridge-ports` past it. Which bound holds is to be decided.

**Where:** `members` and `bridge_ports` in `crates/adapter-snmp/src/bridge_ports.rs`.
