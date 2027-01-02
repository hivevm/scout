# A router is queried once per address its neighbours name

**Observed:** API-routing-neighbours, clause 24, follows each routing neighbour's `address` as a
management address of a neighbour report. An OSPF neighbour's address is its address on the shared
link (`ospfNbrIpAddr`, RFC 4750), so each neighbour of a router names it by another address,
unlike a management address, which every reporter announces alike. Discovery joins two reports
only where they share an address (`Devices::new` in `crates/mod-discovery/src/lib.rs`). A router
with k adjacencies is therefore queried up to k times in one run, and once more for an LLDP
management address that is none of them. The inventory merges the sightings by the strong
identifiers, so the result is right and the cost is not (Q-5). G-2 says "once". The maintainer
kept clause 24 as it is on 2027-01-01 (answer 14 to round 1 of the review of the plan of G-12):
the ADR names the cost in *Consequences*, and ticket 05 of `ospf-and-bgp-neighbours` pins it. A
later spec may decide that discovery does not query an address that a target of the run that
already answered lists among its own addresses. That rule stays partial, since a job that went out
before the answer is not taken back.

**Where:** the reports and the joins of `crates/mod-discovery/src/lib.rs`; the pin of ticket 05 in
`crates/mod-discovery/tests/targets.rs`; clause 24 and *Consequences* of
`docs/adr/API-routing-neighbours.md`.
