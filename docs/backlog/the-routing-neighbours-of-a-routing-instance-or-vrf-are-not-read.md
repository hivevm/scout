# The routing neighbours of a routing instance or VRF are not read

**Observed:** Many routers give the OSPF and BGP tables of a routing instance or VRF only under an
SNMP context (v3) or a community suffix (v2c), as the forwarding table of a VLAN per community or
context is given. The reader of the spec `ospf-and-bgp-neighbours` reads OSPF-MIB, OSPFV3-MIB, and
BGP4-MIB of the default instance alone, so the neighbours of every other instance stay unknown. A
neighbour address that lies in a VRF is also followed, or named, as an address of the default
instance. The maintainer kept this reading out of that spec on 2027-01-01 (decision 5 of the
answers to the questions of the plan of G-12), as a backlog entry and a known limit;
API-routing-neighbours forbids it until a decision takes it up (clause 13). It touches the
credentials a job hands the reader, so its ticket is not one to work unattended
(DEV-agent-harness-of-three §11). It is the same decision as the entry on the forwarding table of
a VLAN per community or context, and one later spec may take up both.

**Where:** the readings of OSPF-MIB, OSPFV3-MIB, and BGP4-MIB that the spec
`ospf-and-bgp-neighbours` adds to `crates/adapter-snmp/`; the credentials of a job in
`crates/core-app/` and `crates/collector/`; the known limits of the entry of `adapter-snmp` in
`docs/ARCHITECTURE.md`.
