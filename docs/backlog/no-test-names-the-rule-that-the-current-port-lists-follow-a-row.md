# No test names the rule that the current port lists follow a row

**Observed:** Clause 22 of `API-bridge-and-resolution-entries` holds the bullet "It must read the
port lists of `dot1qVlanCurrentTable` only where its column `dot1qVlanFdbId` or
`dot1qVlanStatus` has a row." Ticket 05 of `vlans-aggregates-and-spanning-tree` added it when the
maintainer accepted the ADR. No test names that bullet. The review of ticket 05 found it in
round 3, and the maintainer decided to record it here. Read from the tests, not run.

A fix adds a test in `crates/adapter-snmp/tests/bridge_ports.rs` that cites the ADR.

**Where:** `bridge` in `crates/adapter-snmp/src/forwarding.rs`, where it reads the current port
lists; `crates/adapter-snmp/tests/bridge_ports.rs`.
