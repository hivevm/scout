# An endpoint whose device answers in the run of a new list loses its identifier

**Observed:** Since ticket 02 of endpoints-from-mac-and-arp-tables, a queried device whose interface
lists the `learned-mac` of an endpoint joins that endpoint and keeps its identifier (clause 8 of
[API-endpoints-by-learned-mac](../adr/API-endpoints-by-learned-mac.md)). That holds only where the
forwarding list the endpoint was founded on is still in force when the device first answers. Where
the switch that learned the MAC address is read again in the run of the device's first query, before
or after the device, and its forwarding list is stored anew because it changed, the list of the
earlier run is no longer in force. The endpoint's sighting is then that of the device's run, and the
device's sighting of the same run holds the MAC address as its own (clause 5). The endpoint's
sighting names the device and founds nothing, so no device holds the `learned-mac` when the device
is placed. The device gets an identifier of its own, such as `lab/serial=890:S1`, and the endpoint's
identifier `lab/learned-mac=00:00:5e:00:53:12` ends. A run is one pass over the scope, and a
forwarding table that changed at all is stored anew, so this case is a common one. The ADR names "an
endpoint that is later queried keeps its identifier and its history" as a consequence.

Ticket 02 does not solve this and names it as a limit in `docs/ARCHITECTURE.md` (point 34 (1) of
the decisions of 2026-12-27, taken for the maintainer by the reviewer's recommendation). The rule
must be decided before the spec endpoints-from-mac-and-arp-tables closes, in its design revision.
A rule that continues an earlier endpoint by a MAC address the device holds reads the earlier
devices, not the sightings, and no clause of the ADR states it. The ADR's follow-ups already name
"the merge of an endpoint into a device that holds its MAC address once it is queried".

**Where:** `names_a_device` and `endpoint_for` in `crates/mod-inventory/src/identity.rs`, `held`
in `crates/mod-inventory/src/sighting.rs`; clauses 5 and 8 of
[API-endpoints-by-learned-mac](../adr/API-endpoints-by-learned-mac.md).

Drafted: 2026-12-27
