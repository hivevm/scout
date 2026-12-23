# Ticket: A filter of devices or of observations reads its index

<!-- Filed by the design revision of 2026-12-23 (2) from the backlog entry "A filter of devices or
     of observations reads every row", deleted in the same commit. Logic written twice, in two
     forms. Evidence: must-fix 1 of the first review of ticket 16 of `snmp-discovery` found the
     form in the filter of links, fixed there alone in 4a90e14. Q-5 is the goal it costs. -->

## What to build

The SQLite adapter writes the filters of `devices` and of `observations` as
`?n IS NULL OR column = ?n`. No index serves `?n IS NULL`, so SQLite reads every row of the
table. `matches` in `crates/adapter-sqlite/src/topology.rs` builds each `WHERE` from the fields a
filter sets, and its test asserts the plan. The filters of devices and of observations use the
same builder, and each gets a test of its plan. The alias of a device filter reads
`device_aliases_by_alias` through an `EXISTS`, and its plan needs the same check.

## Acceptance criteria

- [ ] Given a filter of devices by a scope, by an identifier, and by an alias, when
      `EXPLAIN QUERY PLAN` runs its statement, then the plan names the index of each field it sets.
- [ ] Given a filter of observations by a scope, when its plan is read, then it names
      `observations_by_scope`.
- [ ] Given the adapter, when `grep -rn "IS NULL OR" crates/adapter-sqlite/src` runs, then it finds
      the doc comment of `matches` in `topology.rs` alone, and no statement.
- [ ] Given the contract tests, when they run on both adapters, then they pass unchanged.

## Read first

- Touches: `crates/adapter-sqlite/src/lib.rs`, `crates/adapter-sqlite/src/topology.rs`,
  `crates/adapter-sqlite/tests/sqlite.rs`
- ADRs: API-sqlite-transaction-per-batch, ARC-topology-derives-after-the-inventory (its clause 5).
- The plan test of the links in `crates/adapter-sqlite/src/topology.rs`, to copy.

## Blocked by

- None (can start immediately)

## Mode

unattended, which the maintainer confirmed on 2026-12-23 (revision questions, item 9), as
[NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md) allows:

- Tests decide each criterion, the plan tests among them.
- The scope is one adapter, and a wrong result costs one revert.
- It touches no ADR, no credential code, and nothing DEV-agent-harness-of-three keeps with the
  human, and it is one ticket under that ADR's cap of three.
- A wrong result shows as a red contract test or a plan test; the review of the branch proves it
  right, and a revert of its merge undoes it.
- Stop: after two red runs of `scripts/check-all.sh` on the same cause, the session writes its
  state here and hands off.
