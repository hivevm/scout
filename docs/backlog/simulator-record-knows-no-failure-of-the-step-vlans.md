# `simulator record` knows no failure of the step `vlans`

**Observed:** From ticket 01 of `vlans-aggregates-and-spanning-tree` on, the SNMP reader sends a
`collect.failure/1` of the new step `vlans` where a VLAN table is cut off. The anonymizer of
`simulator record` refuses a failure whose step is not in its list `STEPS` ("a failure of a step
not known"), and that list lacks `vlans`. Ticket 06 of that spec makes the anonymizer know the
four new kinds, so that a database queried from ticket 01 on can be recorded again, but it does not
name the new step. Until both are done, `simulator record` refuses such a database: each queried
device sends at least one `inventory.vlan/1` ("a kind not anonymized"), and a cut VLAN table also
a failure of `vlans`. The review of ticket 01 found it by reading the code; it was not run.

From ticket 02 on, the reader also sends a failure of the step `bridge-ports` where the map of the
bridge ports, a VLAN table, or `dot1qPortVlanTable` is cut off, and each queried device sends at
least one `inventory.bridge-port/1`. `STEPS` lacks `bridge-ports` too. Ticket 02 found it by
reading the code; it was not run.

From ticket 03 on, the reader also sends a failure of the step `aggregates` where
`dot3adAggPortTable` or `ifStackTable` is cut off, or the interface table where the first has no
row, and each queried device whose tables were read to their end sends at least one
`inventory.aggregate-port/1`. `STEPS` lacks `aggregates`
too. Ticket 03 found it by reading the code; it was not run.

**Where:** `STEPS` and the check of a failure's step in `crates/simulator/src/recording.rs`;
`docs/plan/vlans-aggregates-and-spanning-tree/06-a-recording-anonymizes-the-bridge-entries.md`.
