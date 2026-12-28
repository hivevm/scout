# Ticket: G-7 and G-9 say what their tests decide

<!-- Filed on 2026-12-28 by the design revision of that day, without a spec. A drafted change of
     docs/SPECIFICATION.md (NUC-documents-are-fixed §2), step 4 of the revision: the criteria
     that the Verifies: markers of the directories in scope cite, read against their tests. The
     specification is the maintainer's; this ticket lands nothing without the maintainer's yes. -->

## What to build

Two criteria of [`docs/SPECIFICATION.md`](../../SPECIFICATION.md) say more than their tests
decide, after the spec endpoints-from-mac-and-arp-tables:

- **G-9** reads "the system shall derive the links that no neighbour protocol reports". The
  maintainer decided on 2026-12-27 that it derives them conservatively, in doubt no link (Q-3).
  The tests of `crates/mod-topology/tests/forwarding.rs` decide that no link stands where an
  endpoint is learned at two ports, at a port that is an uplink, or at an interface its reporter
  does not have (clause 5 of ARC-links-derived-from-forwarding-tables). `docs/ARCHITECTURE.md`
  names as known limits of `mod-topology` that a scope spanning a router finds no switch link,
  and that an endpoint learned at an uplink nothing recognizes gets no link. The criterion
  promises every such link.
- **G-7** reads "When an endpoint appears at another switch port, VLAN, or address, the system
  shall record the move with its time." The test
  `an_endpoint_in_vlan_10_then_unknown_then_20_records_no_move` of
  `crates/mod-topology/tests/moves.rs` decides that VLAN 10, then an unknown VLAN, then VLAN 20
  records no move, by the dispatcher's decision on the recommendation of ticket 07's review. The
  endpoint appeared in another VLAN, and no move is recorded.

The drafted change, for the maintainer to accept, amend, or decline:

> 7. **G-7** — When an endpoint appears at another switch port, in another VLAN than that of
>    its latest location where both are known, or at another address, the system shall record
>    the move with its time.
>
> 9. **G-9** — When the MAC tables of the switches are read, the system shall derive the links
>    that no neighbour protocol reports, where the tables leave no doubt about them.

The accepted ADRs that cite G-7 or G-9 are API-endpoints-by-learned-mac,
API-forwarding-and-resolution-entries, ARC-links-derived-from-forwarding-tables, and
ARC-moves-kept-by-the-topology. The revision read no clause of the first two that the narrower
wording moves; the maintainer judges it
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)). G-9's wording follows
[ARC-links-derived-from-forwarding-tables](../../adr/ARC-links-derived-from-forwarding-tables.md)
and G-7's follows clause 3 of
[ARC-moves-kept-by-the-topology](../../adr/ARC-moves-kept-by-the-topology.md), so it moves no
clause of either; the maintainer accepted both ADRs on 2026-12-28. Where the maintainer declines
G-7's change, the VLAN rule of ARC-moves-kept-by-the-topology and its test change instead, in a
ticket of their own.

On 2026-12-28 the maintainer accepted both wordings and judged that no clause of the four ADRs
moves. A second commit corrects the sentences of
`docs/plan/endpoints-from-mac-and-arp-tables/spec.md` and the entry *Move* of
`docs/GLOSSARY.md` that restate G-7.
The *Context* of ARC-moves-kept-by-the-topology quotes G-7, and the *Context* of
ARC-links-derived-from-forwarding-tables quotes G-9, as each stood when its ADR was decided.
Both stay as they read, since the ADRs are accepted
([NUC-decisions-are-proposed-then-accepted §6](../../adr/NUC-decisions-are-proposed-then-accepted.md)).

## Acceptance criteria

- [ ] Given the maintainer's yes to a wording, when the change lands, then G-7 and G-9 of
  `docs/SPECIFICATION.md` read that wording, in a commit of the specification alone.
- [ ] Given the change, when `nuc check` runs, then it passes, and the traceability rule lists
  G-7 and G-9 among the criteria with a test, as before.
- [ ] Given the change, when the session searches the tree for each sentence that quotes or
  restates G-7 or G-9, then none contradicts the new wording, or the hand-off names each that
  does.

## Read first

- Touches: `docs/SPECIFICATION.md`, `docs/GLOSSARY.md`,
  `docs/plan/endpoints-from-mac-and-arp-tables/spec.md`.
- [NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md), on a change of the
  specification.
- ARC-links-derived-from-forwarding-tables and ARC-moves-kept-by-the-topology, accepted on
  2026-12-28, their *Decision*, and Q-3 of the specification.
- The accepted ADRs API-endpoints-by-learned-mac and API-forwarding-and-resolution-entries:
  their *Context*, which names G-7 and G-9, and their *Decision*.
- The sentences that quote or restate G-7 or G-9, among them the *Context* of
  ARC-links-derived-from-forwarding-tables, the *Context* of ARC-moves-kept-by-the-topology,
  and `docs/plan/endpoints-from-mac-and-arp-tables/spec.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the maintainer's.
