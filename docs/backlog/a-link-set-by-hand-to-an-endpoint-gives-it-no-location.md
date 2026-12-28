# A link set by hand to an endpoint gives it no location

**Observed:** since ticket 07 of endpoints-from-mac-and-arp-tables, only the derived link of an
endpoint places it (clause 1 of
[ARC-moves-kept-by-the-topology](../adr/ARC-moves-kept-by-the-topology.md)). An operator who sets a
link by hand between switch A port 5 and endpoint E, where A's forwarding entries show E at port 5,
confirms what the entries say. The link set by hand hides the derived link at that port
([ARC-hand-set-links-are-corrections](../adr/ARC-hand-set-links-are-corrections.md)), so E gets no
location there, and its latest location, where it has one, is marked left. Where the link was set
before E was ever placed, E has no latest location, and its first location elsewhere records no
move. The test `an_endpoint_linked_by_hand_at_its_port_has_no_location` of
`crates/mod-topology/tests/moves.rs` holds this.

The review of ticket 07 asked the maintainer; point 42 (1) of the decisions of 2026-12-28 decided
that a link set by hand does not place the endpoint, one rule being simpler than two, and sent
the wish to the backlog. A remedy lets a link set by hand between a port and an endpoint place
it where the forwarding entries that place it there stand behind it. It needs a change of
clause 1 of ARC-moves-kept-by-the-topology, and an answer to what a link set by hand places where
no entry does.

**Where:** `listed` in `crates/mod-topology/src/moves.rs`; clause 1 of
ARC-moves-kept-by-the-topology.

Drafted: 2026-12-28
