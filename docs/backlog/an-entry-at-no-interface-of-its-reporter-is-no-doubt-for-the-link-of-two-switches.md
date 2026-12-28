# An entry at no interface of its reporter is no doubt for the link of two switches

**Observed:** clause 5 of
[ARC-links-derived-from-forwarding-tables](../adr/ARC-links-derived-from-forwarding-tables.md)
counts an entry at an `interface_index` that resolves to no interface of its reporter as doubt
since 0a334db: the endpoint it names gets no link. Clause 7 reads "A learned at p", so such an
entry puts the forwarding device it names at no port and in neither set of clause 7. It can make
the cover fail, and it can make disjointness pass. The review of ticket 05 of
endpoints-from-mac-and-arp-tables showed it against the branch, in documentation values:

- switch A at `192.0.2.1` learned B at its port 1, and C at an interface A does not have;
- B at `192.0.2.2` learned A and C at its port 2;
- C at `192.0.2.3` learned A and B at its port 1;
- the topology derives the link A1–B2. With the same entry of C at A's port 1 it derives no link,
  since the two sets then share C.

So an entry that does not resolve turns "no link" into a link, against Q-3 (in doubt, no link). On
2026-12-28 the dispatcher decided under point 38 (3) of its decisions, by the review's
recommendation, that such an entry shall count as doubt for clause 7 as for clause 5. The change
belongs to an ADR that supersedes ARC-links-derived-from-forwarding-tables, and to work of its
own, not to ticket 05, which changes no ADR. A
forwarding device named by such an entry then gets no link of clause 7.

The superseding ADR also carries two things ticket 05 left beside it:

- Clause 6 names only the devices clause 5 links. The code makes each switch of a clause-7 link a
  neighbour of the other's port too. Point 38 (4) keeps that, and clause 6 gains the sentence.
- The *Enforcement* lists no test that ticket 05 added beyond its criteria. It gains
  `a_facing_port_with_a_neighbour_report_gives_no_switch_link` (clauses 4, 7, 11), and the tests
  its review added: `a_link_set_by_hand_at_the_far_port_wins_over_a_switch_link` (clause 10),
  `a_report_between_two_switches_at_other_ports_drops_their_switch_link` (clause 11), and
  `a_switch_link_at_a_silent_switch_is_stale` (clause 1).

**Where:** clauses 6 and 7 and the *Enforcement* of ARC-links-derived-from-forwarding-tables;
`joined` and the set `switches` that `placed` passes it, in
`crates/mod-topology/src/forwarding.rs`.
