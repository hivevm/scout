# An endpoint split by hand from its device later vanishes

**Observed:** Since ticket 02 of endpoints-from-mac-and-arp-tables, a queried device whose
interface lists the `learned-mac` of an endpoint joins that endpoint, unless a split by hand keeps
the two apart (clause 8 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md)).
Where the split keeps them apart, the device still holds the MAC address as its own, and clause 5
makes every later sighting of a learned entry of that MAC address name the device. Such a
sighting founds no endpoint and joins none. The endpoint lives on only by the sighting it was
founded on, while the forwarding list of that sighting stays in force. Once the switch that
learned the MAC address is queried again, that list is no longer in force, and the endpoint is
gone from the results. The split by hand stays stored and keeps nothing apart any more.
`an_endpoint_split_by_hand_from_a_device_stays_apart` in
`crates/mod-inventory/tests/endpoints.rs` holds the split within the run of the query only.

Ticket 02 does not solve this and names it as a limit (point 33 (3) of the decisions of
2026-12-27, taken for the maintainer by the reviewer's recommendation). No clause decides what
a split by hand of an endpoint from the device that holds its MAC address means for the later
sightings of that MAC address.

Clause 11 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md)
holds a split by hand over the reports of one derivation only. A device that continued the
endpoint keeps its identifier where it later answers at an address the split names, and a
split entered after the continuation names nothing the device lists.

Candidates, for an ADR to weigh:

- a split by hand of an endpoint from a device makes clause 5 skip that device for that MAC
  address, so the learned entries keep feeding the endpoint;
- the endpoint keeps its identifier as a device no longer seen. The plan
  `docs/plan/subject-data-lifetime/` decides against such a device: a device of which no
  observation read into a sighting is stored leaves the inventory;
- such a split is refused, and the operator corrects the device's interface instead.

**Where:** `names_a_device` and `endpoint_for` in `crates/mod-inventory/src/identity.rs`; clauses 5
and 8 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md);
clauses 17 and
19 of
[API-devices-merge-by-identifier-strength](../adr/API-devices-merge-by-identifier-strength.md).
