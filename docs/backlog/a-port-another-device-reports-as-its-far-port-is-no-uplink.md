# A port another device reports as its far port is no uplink

**Observed:** ARC-links-derived-from-forwarding-tables §4 makes a port an uplink where a neighbour
report of the device itself is in force at that port, or where the device learned another
forwarding device there. A report of another device that names the port as its far port makes it
no uplink. The review of ticket 03 of endpoints-from-mac-and-arp-tables showed it by a throwaway
test, in documentation values:

- switch B at `192.0.2.2` reports by LLDP switch A at `192.0.2.1`, at A's port `ge5`;
- A reports no neighbour, and learned the endpoint E, `00:00:5e:00:53:01`, at `ge5`;
- the topology lists the one-sided link from B to A's `ge5`, and beside it a derived link from
  A's `ge5` to E.

The ADR's title says the topology derives a link "only where no neighbour protocol reports at its
ports", and a neighbour protocol reports at `ge5`, from B's side. On 2026-12-27 the dispatcher
kept clause 4 as written for ticket 03 and the flip of the ADR (point 35 (2) of its decisions,
by the review's recommendation), and sent the gap here.

A fix adds a third bullet to clause 4, by an ADR that supersedes it, before work on it: a port is
an uplink where a report in force of another device names it as its far port and the port
resolves. The derivation then reads the far ports of the reports it already builds.

**Where:** `placed` in `crates/mod-topology/src/forwarding.rs`, and the set `reported` that
`crates/mod-topology/src/lib.rs` passes it.
