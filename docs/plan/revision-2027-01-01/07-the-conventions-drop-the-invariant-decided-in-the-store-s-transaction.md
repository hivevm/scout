# Ticket: The conventions drop the invariant decided in the store's transaction

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A rule to drop (NUC-design-is-revised §7), which
     the maintainer decides: it prevented nothing since the last revision, and an ADR decides its
     one case. -->

## What to build

`docs/CONVENTIONS.md` holds the entry "An invariant over several rows is decided in the store's
transaction". Its one case and its one evidence is the last administrator token, from the review
of ticket 06 of `snmp-discovery`. Clause 7 of
[API-rest-on-axum-with-tokens](../../adr/API-rest-on-axum-with-tokens.md) decides that case
itself: "The store must refuse, in the transaction of its write, to revoke or to delete the last
unrevoked administrator token." The contract test
`the_last_unrevoked_administrator_token_is_neither_revoked_nor_deleted` of
`crates/core-app/src/contract.rs` holds it for every store.

Since the revision of 2026-12-28 no change in a review and no ticket met an invariant over several
rows of the store. The conventions ask that few entries hold rather than many be skimmed, and
[`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) drops what prevented
nothing.

After this ticket the entry is gone from `docs/CONVENTIONS.md`. The ADR's clause and its test
stay. The maintainer said yes to the drop on 2027-01-01 (point 33 of the decisions).

## Acceptance criteria

- [ ] Given the maintainer's yes to the drop of point 33, when `docs/CONVENTIONS.md` is read,
  then it holds no entry on an invariant over several rows.
- [ ] Given the tree, when `git grep -n "decided in the store's transaction"` runs, then it finds
  no sentence that points to the dropped entry.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `docs/CONVENTIONS.md`.
- The ADRs that bind the path, by `nuc sense binding-adrs --compact --path docs/CONVENTIONS.md`;
  NUC-documents-are-fixed §6 on what an entry holds.
- Clause 7 of API-rest-on-axum-with-tokens.

## Blocked by

- None (can start immediately)

## Mode

unattended, since the maintainer decided the drop (NUC-design-is-revised §7) on 2027-01-01:

- `git grep` and `nuc check` decide the criteria;
- a wrong result costs one revert of `docs/CONVENTIONS.md`;
- it touches no credential code and no path the harness ADR keeps with the human;
- the review notices an entry or a sentence dropped beyond the one entry;
- stop: where a document other than `docs/CONVENTIONS.md` relies on the entry, the session writes
  where it stands into this file and hands off.
