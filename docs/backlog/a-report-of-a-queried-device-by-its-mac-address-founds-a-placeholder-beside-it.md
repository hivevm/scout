# A report of a queried device by its MAC address founds a placeholder beside it

**Observed:** Clause 23 of
[API-neighbours-end-at-their-endpoint](../adr/API-neighbours-end-at-their-endpoint.md) ends a
report of a neighbour that no device holds at an endpoint that no query joined. Two neighbouring
doubles stay, each a placeholder beside the device a query joined:

- a report whose chassis ID a queried device holds only as the MAC address of an interface
  (clause 5 of [API-endpoints-joined-by-one-device](../adr/API-endpoints-joined-by-one-device.md)).
  No device holds the chassis ID as an identifier, and no endpoint of that MAC address exists, so
  clause 22 founds a placeholder;
- a report whose chassis ID is the `learned-mac` of a queried device that is known by weak
  identifiers alone, such as a host that answers with its address and its name. The third
  condition of clause 23 leaves that device out, so clause 22 founds a placeholder.

Both are outside clause 23 by design: lesser finding 5 of round 1 and the backlog note of round 2
of the review of that ADR, in ticket 07 of revision-2026-12-29, named them. The review of the
branch asked whether they go to the backlog, and the maintainer decided by its recommendation:
one entry. A remedy decides, in an ADR, whether such a report ends at the queried device, and by
which of the device's MAC addresses.

**Where:** `far` and `endpoint` in `crates/mod-topology/src/lib.rs`; clauses 22 and 23 of
API-neighbours-end-at-their-endpoint.
