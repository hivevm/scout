# A move across a new identifier of an endpoint is lost

**Observed:** since ticket 07 of endpoints-from-mac-and-arp-tables, the topology keys each latest
location and each move by the device's identifier (clause 2 of
[ARC-moves-kept-by-the-topology](../adr/ARC-moves-kept-by-the-topology.md)). Where the inventory
gives an endpoint a new identifier, the latest location of the old identifier stays, marked left,
until the prune of ticket 13 deletes it. The new identifier gets a latest location of its own and
no move, since it has no latest location before. A real move that happens across that change is
lost: scenario, E is `lab/learned-mac=00:00:5e:00:53:01` at switch A port 5; it moves to port 6,
and in the same run its device answers and gets the identifier `lab/serial=890:S1`. The topology
lists the old identifier left at port 5, the new one placed at port 6, and no move. The entry on
an endpoint whose device answers in the run of a new list
([its file](an-endpoint-whose-device-answers-in-the-run-of-a-new-list-loses-its-identifier.md))
shows that the identifier changes in a common case. A merge or a split by hand changes it too.

The review of ticket 07 named the case as a lesser finding, and the fix of that review recorded it
here; `docs/ARCHITECTURE.md` names it as a known limit of `mod-topology`. A remedy reads the aliases
a merge leaves, or the identifiers the inventory continues, when it looks up the latest location
before. It belongs with the rule on keeping an endpoint's identifier, decided in the design revision
of the spec.

**Where:** `record` in `crates/mod-topology/src/moves.rs`; clause 2 of
ARC-moves-kept-by-the-topology; clause 8 of
[API-endpoints-by-learned-mac](../adr/API-endpoints-by-learned-mac.md).

Drafted: 2026-12-28
