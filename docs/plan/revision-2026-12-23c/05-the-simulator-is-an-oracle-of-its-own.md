# Ticket: The simulator of the SNMP adapter is an oracle of its own

<!-- Filed by the design revision of 2026-12-23 (3). A test whose oracle shares the code under
     test, and a helper written a third time. Evidence: finding 13 of the review of ticket 10 of
     snmp-discovery (#31), left under its *Doubts*; must-fix 1 of the review of ticket 09 of
     revision-2026-12-23b (#37), whose decision on `of_kind` was left to the maintainer. -->

## What to build

`crates/adapter-snmp/src/simulator.rs` builds every object it serves from `crate::mib`, the
constants the adapter reads by. A wrong OID in `mib.rs` therefore passes `tests/simulator.rs` and
the end-to-end tests of `crates/app/tests/run.rs` and `serve.rs`. The tests built on
`tests/support/` write their OIDs as literals and stay independent, though the doc of
`tests/support/mod.rs` says their identifiers "come from the MIBs the adapter names in
src/mib.rs".

- The simulator writes the OIDs it serves as literals of its own, read from the MIBs, and imports
  nothing from `crate::mib`.
- `of_kind` in `tests/simulator.rs` matches a kind by its name alone, a weaker oracle than
  `support::of_kind`, which matches the version too. It matches the version as well.
- The comments on the features `simulator` and `fuzzing` (`crates/adapter-snmp/Cargo.toml`,
  `src/fuzzing.rs`) say that a build of the workspace compiles them, since `fuzz` and the
  dev-dependency of `app` enable them, and a build of `app` alone leaves them out.
- The doc of `tests/support/mod.rs` says where its OIDs come from.

## Acceptance criteria

- [ ] Given `crates/adapter-snmp/src/simulator.rs`, when it is read, then it names no item of
      `crate::mib`.
- [ ] Given a constant of `crates/adapter-snmp/src/mib.rs` changed by one arc, when the tests of
      `adapter-snmp` with the feature `simulator` and of `app` run, then at least one fails.
- [ ] Given an observation of the right name and another version, when `of_kind` of
      `tests/simulator.rs` reads a batch, then it does not return it.
- [ ] Given the suites of `adapter-snmp` and `app`, when they run, then they pass unchanged.

## Read first

- Touches: `crates/adapter-snmp/src/simulator.rs`, `crates/adapter-snmp/tests/simulator.rs`,
  `crates/adapter-snmp/tests/support/mod.rs`, `crates/adapter-snmp/Cargo.toml`,
  `crates/adapter-snmp/src/fuzzing.rs`
- ADRs: API-snmp-through-proto-snmp (clauses 1 and 4, its *Latitude* on the simulator).
- Conventions: "A test builds its payloads from the generated types".

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10:

- Tests decide the criteria: the suites of `adapter-snmp` with the feature `simulator` and of
  `app`; the second criterion is shown once, by a constant changed and the failing test named in
  the hand-off.
- The scope is isolated: the simulator, its test, and two docs. A wrong result costs one revert of
  the pull request.
- It touches no function of clause 11: the simulator serves SNMPv2c agents to tests and stores,
  seals, and hands out no credential. From its claim it counts as one of the three open tickets of
  clause 9.
- A wrong result shows as a suite that fails, or as `simulator.rs` still naming `crate::mib`. A
  revert undoes it. `scripts/check-all.sh` green proves it right.
- The stop: two attempts at a criterion that fail, or a change the criteria do not name outside
  the paths above; the session then leaves its state here and hands off.
