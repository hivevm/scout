# A second device known by weak identifiers alone joins the same endpoint

**Observed:** Clause 8 of
[API-endpoints-by-learned-mac](../adr/API-endpoints-by-learned-mac.md), which
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md)
takes over word for word, joins a queried device to the endpoint whose `learned-mac` one of its
interfaces lists while that endpoint is known by weak identifiers alone. A device that answers
with no strong or medium identifier leaves the endpoint known by weak identifiers alone after the
join. So a second such device that lists the same MAC address, while the list that founded the
endpoint is in force, joins the same endpoint too: two queried devices become one device by the
`learned-mac` and their addresses alone. `endpoint_for` of
`crates/mod-inventory/src/identity.rs` decides it so.

The pin `a_second_device_known_by_weak_identifiers_alone_joins_the_same_endpoint` of
`crates/mod-inventory/tests/endpoints.rs` shows it: the endpoint of run 1, a device at one address
that lists the MAC address in run 2, and one at another address in run 3, are one device under the
endpoint's identifier.

Whether that is a merge of two devices by a weak identifier, which G-5 and clause 8 of
[API-devices-merge-by-identifier-strength](../adr/API-devices-merge-by-identifier-strength.md)
forbid, or the recognition that clause 8 means, is not decided. Round 2 of the review of that ADR
found it, and on 2026-12-28 the dispatcher left it to the next design revision.

Clause 11 does not copy the join: it continues only an earlier device known by weak identifiers
alone, and one device once. It can move the identifier instead. Where the first device joined by
weak identifiers alone and a second device's sighting is seen before every sighting of the first,
by a clock that runs behind, the second device continues the identifier and the first gets a new
one.

Candidates, for the revision to weigh:

- clause 8 joins only an endpoint that no queried device joined before, so the second device
  founds its own;
- clause 8 stays as it reads, and an ADR says why a shared learned MAC address recognizes the
  device and merges none.

**Where:** `endpoint_for` in `crates/mod-inventory/src/identity.rs`; clause 8 of
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md);
G-5.

Drafted: 2026-12-28
