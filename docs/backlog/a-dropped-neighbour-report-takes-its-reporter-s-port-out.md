# A dropped neighbour report takes its reporter's port out

**Observed:** since ticket 01 of the spec neighbour-reports, a neighbour known only by what names
no device has no identifier, and `Built::add` in `mod-topology` drops its report
(clause 21 of API-devices-merge-by-identifier-strength). It returns before it records the
reporter's port. So that port is missing from the ports of the topology where no other report
names it, and a port that two neighbours were reported at, one of them dropped, is no longer
listed as shared. Where all reports of a device are dropped, the device also counts as not
reporting, which the state of a link in conflict reads. Review round 1 of ticket 01 (#88), lesser
finding 6, noted it on 2026-12-25; the design revision of that spec read it in the code and
recommended not to file a ticket. No test pins it, no probe was run, and no device has shown it.

A fix decides whether a report without a neighbour's identifier still names its reporter's port,
and whether it counts as a neighbour of a shared port. It touches the ports the topology lists
and needs criteria of its own.

**Where:** `Built::add`, `Built::port`, and `Built::conflicts` in `crates/mod-topology/src/lib.rs`;
`Port` in `crates/core-model/src/topology.rs`.
