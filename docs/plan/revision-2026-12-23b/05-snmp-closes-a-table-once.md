# Ticket: The SNMP adapter closes a table in one place; the collector sets a failure's subject

<!-- Filed by the design revision of 2026-12-23 (2). Logic written a second time, five times.
     Evidence: the first review of ticket 08 of `snmp-discovery` (an empty table sent nothing) and
     its second (cc2b8cb); the mutants that survived in the second review of ticket 09 (`cdp`
     pushing by `table.cut.is_none()`, `lldp` by `!stopped`), fixed in 32d3fd5 and af3ba1a;
     finding 10 of the review of ticket 08 (0876b57); ticket 17 reworked both builders of a
     failure (62fefcd). -->

## What to build

Each table of `crates/adapter-snmp/src/read.rs` (components, interfaces, addresses) and
`neighbours.rs` (LLDP, CDP, `close`) repeats the same steps: push each row with its completeness,
send the empty list where the table sends one, then mark a cut. The cut that becomes a failure
and the empty failure list are clauses 2 and 3 of API-failures-are-complete-lists; the
completeness of each table is the repository's rule of lists. One function of the adapter takes a
table read and these choices, and each table calls it.

The adapter's `failure()` sets the subject of a failure, and the collector sets it again
(`crates/collector/src/lib.rs`); clause 4 of the ADR gives it to the collector. The adapter
stops setting it.

## Acceptance criteria

- [ ] Given each table, when its read is cut, empty, or whole, then the tests of
      `crates/adapter-snmp/tests/` pass unchanged.
- [ ] Given the adapter, when a table's closing steps are read, then they stand in one function.
- [ ] Given a failure of the adapter, when the collector stamps it, then its subject is the asked
      address, and the adapter's code sets no subject.

## Read first

- Touches: `crates/adapter-snmp/src/read.rs`, `crates/adapter-snmp/src/neighbours.rs`,
  `crates/collector/src/lib.rs`
- ADRs: API-failures-are-complete-lists, API-snmp-through-proto-snmp.
- Conventions: "A fallback stands only with the test that reaches it".

## Blocked by

- None (can start immediately)

## Mode

with the human: the adapter holds credentials in memory, and DEV-agent-harness-of-three never
works credential code unattended.
