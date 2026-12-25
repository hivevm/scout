# An unspecified chassis ID joins the neighbours that announce it

**Observed:** The SNMP adapter leaves the unspecified address out of the management addresses a
neighbour announces since 2026-12-25 (ticket 06 of the revision of 2026-12-25). An LLDP chassis
ID of the subtype "network address" still reads `0.0.0.0` or `::`, as its textual form, where the
neighbour announces that address. `mod-topology` makes every non-empty chassis ID a `chassis-id`
identifier of the neighbour. So two neighbours that each announce such a chassis ID meet as one
placeholder: the harm the ticket ended for the management address, by the field beside it. The
review of ticket 06 confirmed this in the code and did not see such a chassis ID on a device. The
port ID of the same subtype stays out of this entry: it names a port of a neighbour and joins no
two devices.

**Where:** `chassis_id` and `network_address` in `crates/adapter-snmp/src/neighbours.rs`;
`neighbour_ids` in `crates/mod-topology/src/lib.rs`.
