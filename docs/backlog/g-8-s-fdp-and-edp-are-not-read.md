# G-8's FDP and EDP are not read

**Observed:** G-8 asks for links from neighbour reports by LLDP, CDP, FDP, or EDP. The SNMP reader
reads LLDP and CDP alone. No reading, no agent of the simulator, and no test names FDP or EDP. The
traceability check counts G-8 as tested by the tests of LLDP and CDP, so it does not show the gap.
Both protocols have only vendor MIBs: FDP those of Foundry, Brocade, and Ruckus, EDP that of
Extreme Networks. The specification's *Provenance* asks for the vendor's MIB text and a device of
our own to record, and no such device is in view. Their reports would be links of the kind
`topology.neighbor/1` under the ADRs of G-8, the opposite of the routing neighbours of G-12. The
maintainer kept them out of the spec `ospf-and-bgp-neighbours` on 2027-01-01 (decision 13 of the
answers to the questions of the plan of G-12), with this entry.

**Where:** the neighbour readings in `crates/adapter-snmp/src/neighbours.rs`; the columns in
`crates/adapter-snmp/src/mib.rs`; the agents in `crates/adapter-snmp/src/simulator.rs`; the
known limits of the entry of `adapter-snmp` in `docs/ARCHITECTURE.md`.
