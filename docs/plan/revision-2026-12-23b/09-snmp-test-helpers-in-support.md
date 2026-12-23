# Ticket: The tests of the SNMP adapter share their helpers through `support/`

<!-- Filed by the design revision of 2026-12-23 (2). Logic written a second time. Evidence:
     ticket 17 of `snmp-discovery` changed the same knowledge in three test files (62fefcd,
     192a286). -->

## What to build

`job`, `dispatch`, `of_kind`, `oid`, `text`, and `failures` stand in both
`crates/adapter-snmp/tests/inventory.rs` and `tests/neighbours.rs`. `failures` holds the knowledge
that an empty step is the empty list twice. They move into `tests/support/mod.rs`.

## Acceptance criteria

- [ ] Given the tests of the adapter, when each helper is searched for, then it is defined once,
      in `tests/support/`.
- [ ] Given the tests, when they run, then they pass with the same names and the same count.

## Read first

- Touches: `crates/adapter-snmp/tests/inventory.rs`, `crates/adapter-snmp/tests/neighbours.rs`,
  `crates/adapter-snmp/tests/support/mod.rs`
- Conventions: "A test builds its payloads from the generated types".

## Blocked by

- docs/plan/revision-2026-12-23b/06-identifiers-rendered-one-way.md (the same test file)

## Mode

with the human: the tests hold credentials of the test agent (DEV-agent-harness-of-three).
