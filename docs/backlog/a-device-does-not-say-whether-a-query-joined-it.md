# A `Device` does not say whether a query joined it

**Observed:** Clause 23 of
[API-neighbours-end-at-their-endpoint](../adr/API-neighbours-end-at-their-endpoint.md) ends a
report at an endpoint only where no sighting of a query has joined it. A `Device` keeps no
sightings, so `endpoint` of `mod-topology` reads that condition, and that the device is known by
weak identifiers alone, through one check: the device holds no identifier but a `learned-mac`, and
its history of addresses is empty. A sighting of a query that the collector sends names the
address it was asked at, which the history keeps, so the check holds for every run.

It misses a sighting of a query whose subject names no address and no identifier that recognizes
a device: a virtual router MAC address as its `mac` or `chassis-id` alone, or an identifier of the
empty value. Where its interface lists the endpoint's MAC address, clause 8 of
[API-endpoints-joined-by-one-device](../adr/API-endpoints-joined-by-one-device.md) joins it, and
the device still holds its `learned-mac` alone and an empty history of addresses. A report of that
chassis ID then ends at a device a query joined. The review of ticket 07 of revision-2026-12-29
showed it on the inventory. The collector names each subject by the address asked
(`crates/collector/src/lib.rs`), and the intake refuses only an empty subject
(`crates/core-app/src/core.rs`), so no run sends such a sighting today.

The maintainer let the gap stand as a named limit (the review's question 1, decided by its
recommendation). A remedy gives `Device` a field that says whether a query joined it, in
`core-model` and in the stores, and has `endpoint` read it; or the intake refuses a subject that
names no address and no identifier that recognizes a device.

**Where:** `endpoint` in `crates/mod-topology/src/lib.rs`; `Device` in
`crates/core-model/src/device.rs`; `joined_by_a_query` in `crates/mod-inventory/src/identity.rs`;
the entry of `mod-topology` in `docs/ARCHITECTURE.md`.
