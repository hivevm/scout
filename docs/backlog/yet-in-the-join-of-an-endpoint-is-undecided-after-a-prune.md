# "Yet" in the join of an endpoint is undecided after a prune

**Observed:** Clause 8 of
[API-endpoints-joined-by-one-device](../adr/API-endpoints-joined-by-one-device.md) joins a
sighting of a query to an endpoint only where no sighting of a query has joined that endpoint
yet, in the order of clause 4 of API-neighbours-end-at-their-endpoint. The inventory reads "yet"
over the sightings of one derivation: `joined_by_a_query` asks the sightings of the device as
this derivation builds it. A prune can end every observation of the first device that joined the
endpoint, while the list that founded the endpoint stays in force. The next derivation then reads
no sighting of that first device, so a second device becomes the first sighting of a query to
reach the endpoint, and clause 8 joins it. The ADR does not say whether "yet" counts the
sightings of the derivation or every sighting a derivation ever joined. No test traces the case.

The review of the ADR of ticket 06 of revision-2026-12-29 named it under *could not verify*. The
branch review of that ticket asked the maintainer, who decided by its recommendation: the
question goes to the backlog for the next design revision.

**Where:** `endpoint_for` and `joined_by_a_query` in `crates/mod-inventory/src/identity.rs`;
clause 8 of API-endpoints-joined-by-one-device; the prune of
[API-subject-data-ends-after-absence](../adr/API-subject-data-ends-after-absence.md).
