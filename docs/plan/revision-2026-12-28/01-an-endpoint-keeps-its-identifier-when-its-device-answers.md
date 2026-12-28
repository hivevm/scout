# Ticket: An endpoint keeps its identifier when its device answers

<!-- Filed on 2026-12-28 by the design revision of that day, without a spec. Survey candidate
     with evidence: ticket 02 of endpoints-from-mac-and-arp-tables took three rounds of review,
     the most of the spec, and its first two rounds found clause 8 of API-endpoints-by-learned-mac
     held only within one run or one list in force; the review of ticket 07 found the move lost
     across the same change. The dispatcher left the rule to this revision, by the recommendation
     of ticket 02's review round 2. Made from the backlog entries
     an-endpoint-whose-device-answers-in-the-run-of-a-new-list-loses-its-identifier.md and
     a-move-across-a-new-identifier-of-an-endpoint-is-lost.md, which this ticket's commit
     deletes. -->

## What to build

An endpoint founded by its `learned-mac` keeps its identifier and its history once its device
answers a query, also where the switch that learned the MAC address is read again in the run of
the device's first query. Today clause 8 of
[API-endpoints-by-learned-mac](../../adr/API-endpoints-by-learned-mac.md) joins the device to the
endpoint only while the forwarding or resolution list that founded the endpoint is still in
force. A switch read in the same run stores a changed list anew, the old one leaves force, the
device's sighting holds the MAC address as its own (clause 5), and the device gets an identifier
of its own. The endpoint's identifier ends, its latest location stays under the old identifier,
marked left, and a move across that change is lost (clause 2 of
[ARC-moves-kept-by-the-topology](../../adr/ARC-moves-kept-by-the-topology.md)). A run is one
pass over the scope, so the case is common. The ADR's *Consequences* promise the opposite: "an
endpoint that is later queried keeps its identifier and its history".

The rule is a decision, and clause 8 is accepted, so the session first proposes an ADR through
`propose-adr` that supersedes API-endpoints-by-learned-mac, or the maintainer names another
form. The options the revision saw, for the ADR to weigh:

- **(a) The founding reads the stored lists, not only those in force.** The endpoint stands for
  a MAC address from the earliest stored entry that named it, while that entry is stored. It
  reads lists that are no longer in force, against clause 3 today, and it ends once the prune
  deletes that entry: round 2 of ticket 02's review found that of the same reading.
- **(b) The inventory continues the endpoint from its earlier results.** A sighting of a query
  whose interface lists a MAC address that exactly one earlier device holds as its `learned-mac`
  continues that device's identifier. `continued_by` of `crates/mod-inventory/src/names.rs` does
  this today for an endpoint's own sighting, and API-derive-per-wave §13 and
  API-devices-merge-by-identifier-strength §14 let a module derive from its earlier results. It
  outlives the prune as every identifier does.
- **(c) The limit stays.** `docs/ARCHITECTURE.md` keeps naming it, and the operator merges by
  hand (G-13). The sentence of the ADR's *Consequences* stays as it reads until an ADR
  supersedes it or a normalization restates it (NUC-decisions-are-proposed-then-accepted §6).

The revision recommends none before the maintainer chose; it did not try (a) or (b) in code. The
latest location and the moves follow the kept identifier under (a) and (b), with no change to the
topology. After the maintainer's choice the session implements it test first.

On 2026-12-28 the maintainer chose (b).

## Acceptance criteria

- [ ] Given the maintainer's choice of (b), when the session starts the implementation,
  then a `proposed` ADR records the rule, its alternatives, and its *Enforcement*, and the
  maintainer has said yes to it.
- [ ] Given an endpoint `lab/learned-mac=00:00:5e:00:53:12` founded in run 1, when in run 2 the
  switch that learned it answers with a changed forwarding list and the device whose interface
  lists that MAC address answers for the first time, in either order, then the device keeps the
  identifier `lab/learned-mac=00:00:5e:00:53:12` under (b).
- [ ] Given that endpoint at switch A port 5, when in the run of its device's first query it is
  learned at port 6, then the topology lists one latest location of that identifier at port 6
  and one move from port 5 to port 6, under (b).
- [ ] Given the change, when `nuc gate` runs, then it passes, and each existing test of
  `crates/mod-inventory/tests/endpoints.rs` and `crates/mod-topology/tests/moves.rs` passes
  unchanged, or the hand-off names each changed one with its reason.

## Read first

- Touches: `crates/mod-inventory/src/identity.rs`, `crates/mod-inventory/src/names.rs`,
  `crates/mod-inventory/src/sighting.rs`, `crates/mod-inventory/tests/endpoints.rs`,
  `crates/mod-topology/tests/moves.rs`, `docs/adr/`, `docs/ARCHITECTURE.md`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each:
  in full API-endpoints-by-learned-mac (clauses 3, 5, 8),
  API-devices-merge-by-identifier-strength (clauses 12, 14), API-lists-in-force-by-order, and
  API-derive-per-wave (clauses 10 to 15).
- `docs/ARCHITECTURE.md`, the entry of `mod-inventory`, its known limits.
- `docs/CONVENTIONS.md`: "A rule about a device holds for the device, not for one report of it".
- The backlog entry `an-endpoint-split-by-hand-from-its-device-later-vanishes.md`, which the
  same ADR may decide too.

## Blocked by

- None (can start immediately)

## Doubts

- The ticket holds an ADR proposal, the maintainer's yes, and the implementation, and its first
  criterion is decided by no test. Two tickets, the implementation blocked by the ADR, would fit
  one session each. It stays one ticket by the dispatcher's decision.

## Mode

with the human: the rule supersedes an accepted ADR, and the maintainer says yes to the proposed
ADR before any code.
