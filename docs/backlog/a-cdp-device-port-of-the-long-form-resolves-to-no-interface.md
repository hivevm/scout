# A CDP device port of the long form resolves to no interface

**Observed:** The SNMP adapter types `cdpCacheDevicePort` as `interface-name` (ticket 09).
CISCO-CDP-MIB (revision 200503210000Z) says the value "will typically be the value of the ifName
object". The review of ticket 09 claimed that many devices send the long form instead, such as
`GigabitEthernet0/2`, which matches `ifDescr`, not `ifName`. That is an assumption: nothing in this
repository shows it, and no device has been recorded sending it. `mod-topology` resolves an
`interface-name` against the interface names of the neighbour alone, so such a port resolves to
no interface and keeps its reported name. The effect depends on what else is reported:

- Where the neighbour's own LLDP report names the interface, the fold joins the CDP link into the
  LLDP one. That link is confirmed, with the long form as its port hint.
- With the CDP report alone, the link ends at the neighbour's unresolved port, and it is
  one-sided.
- A conflict is missed. Where the neighbour reports another device at that interface, both links
  stay one-sided, since a port that resolves to no interface contradicts nothing.

Step 2.1 of the plan of the spec neighbours-meet-their-device showed the three cases on 2026-12-26,
with made-up observations derived through `mod-topology`. The review of ticket 09 found the entry;
the dispatcher kept the type `interface-name` on 2026-12-23 and sent the match to the backlog.

A fix needs the interface's `ifDescr` first. `inventory.interface/1` holds `ifName` in
`name`, `ifDescr` there only where `ifName` is empty, and `ifAlias` in `description`
(`interfaces` in `crates/adapter-snmp/src/read.rs`). A device with both names stores no
`ifDescr`. A fix adds a field for it, and `mod-topology` then matches an `interface-name`
that names no interface against that field, when exactly one interface holds it.

On 2026-12-25 the maintainer answered that the first CDP vendor is not near (question 4 of the
review of the plan of the spec neighbour-reports), so that spec left this entry here. On
2026-12-26 the maintainer kept it here again (Q7 of step 2.1 of the plan of
neighbours-meet-their-device).

**Where:** `resolve` in `crates/mod-topology/src/port.rs`; the CDP port in
`crates/adapter-snmp/src/neighbours.rs`.
