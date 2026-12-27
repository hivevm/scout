# The forwarding table of a VLAN per community or context is not read

**Observed:** Cisco switches give BRIDGE-MIB's forwarding table per VLAN: a v2c request reads the
VLAN's table under the community `<community>@<vlan>`, a v3 request under the context `vlan-<vlan>`.
Without it, such a switch gives the table of its default VLAN alone, and its endpoints in other
VLANs stay unknown. The maintainer kept this reading out of the spec
endpoints-from-mac-and-arp-tables on 2026-12-27 (point 3), as a backlog entry and a known limit;
API-forwarding-and-resolution-entries §8 forbids it until a decision takes it up. It touches the
credentials a job hands the reader, so its ticket is not one to work unattended
(DEV-agent-harness-of-three §11).

**Where:** the reading of the forwarding table in `crates/adapter-snmp/`; the credentials of a job
in `crates/core-app/` and `crates/collector/`; the known limits of the entry of `adapter-snmp` in
`docs/ARCHITECTURE.md`.
