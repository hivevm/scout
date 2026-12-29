# Moves and latest locations are exempt from API-subject-data-ends-after-absence by another ADR

**Observed:** ARC-moves-kept-by-the-topology extends clauses 8, 12, and 15 of
API-subject-data-ends-after-absence: the prune deletes moves older than their retention and latest
locations
left longer than the retention of the observations, which those clauses otherwise exclude. The
maintainer decided the extension on 2026-12-27 (point 23 of the answers to the plan
endpoints-from-mac-and-arp-tables) in place of a supersession, and its acceptance is the
explicit yes. The record's `Extends:` field takes `NUC-` clauses alone (NUC-base-is-fixed §1), so
the exemption stands in the text of clause 6 alone. A reader of API-subject-data-ends-after-absence
does not see
it there. The next normalization folds the two ADRs, so that one clause states what pruning and
an adapter may delete.

**Where:** `docs/adr/API-subject-data-ends-after-absence.md` clauses 8, 12, and 15;
`docs/adr/ARC-moves-kept-by-the-topology.md` clauses 2 and 6; the next run of the `normalize`
skill.
