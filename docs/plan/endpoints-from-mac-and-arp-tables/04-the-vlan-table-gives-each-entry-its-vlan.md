# Ticket: Q-BRIDGE-MIB's forwarding table gives each entry its VLAN

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Questions 1 and
     12 of step 2.1 are drafted with their recommendations. Every value here is a documentation
     value. -->

## What to build

The reader reads the forwarding table from Q-BRIDGE-MIB first, which gives each entry its VLAN,
and falls back to BRIDGE-MIB's table. Both readings get their fuzz targets.

- The agents of the simulator serve `dot1qTpFdbTable` and `dot1qVlanCurrentTable` with
  `dot1qVlanFdbId` (API-forwarding-and-resolution-entries §15).
- The reader reads `dot1qTpFdbTable`; where it has no row, it reads `dot1dTpFdbTable` as ticket 01
  does (clause 8). It sets `vlan` where exactly one VLAN maps to the entry's filtering database,
  else 0
  (clause 10). It maps every status, `mgmt` to `static` (clause 11).
- `crates/fuzz` gains a target per forwarding table, through the seam of the feature `fuzzing`,
  with seeds and a replay test (clause 16).
- The entry of `adapter-snmp` in `docs/ARCHITECTURE.md` names the tables, the fuzz targets, and
  the known limit of a switch that gives its table per VLAN only (point 3, the backlog entry on
  the forwarding table of a VLAN per community or context).

## Acceptance criteria

- [ ] Given an agent whose Q-BRIDGE table holds entries in filtering databases 1 and 2, VLAN 10
      mapped to database 1 and VLANs 20 and 30 both to database 2, when read, then the entries of
      database 1 carry VLAN 10 and those of database 2 carry 0:
      `a_filtering_database_of_one_vlan_gives_its_vlan` of
      `crates/adapter-snmp/tests/forwarding.rs`.
- [ ] Given an agent with an empty Q-BRIDGE table and a BRIDGE-MIB table of two entries, when read,
      then the two entries are sent with VLAN 0:
      `the_bridge_table_is_read_where_the_vlan_table_has_no_row`.
- [ ] Given entries of the statuses other, invalid, learned, self, and mgmt, when read, then each is
      sent as `other`, `invalid`, `learned`, `self`, and `static`:
      `each_status_is_sent_by_its_name`.
- [ ] Given the fuzz targets, when `cargo test -p adapter-snmp --test fuzz_replay` runs, then it
      replays the seeds of both targets; `cargo +<pinned nightly> fuzz build --fuzz-dir crates/fuzz`
      builds them, where the nightly is installed.
- [ ] Given the run of ticket 01's test over an agent that serves the Q-BRIDGE table alone, then the
      endpoints are listed as before: the test `a_run_over_a_switch_lists_the_endpoints_it_learned`
      passes with an agent of either table, by a second case in the same file named
      `a_run_over_a_vlan_aware_switch_lists_the_endpoints_it_learned`.
- [ ] Given each new test, the line above it cites
      `Verifies: API-forwarding-and-resolution-entries`,
      and the replay test cites Q-8 too.
- [ ] Given the change, `git diff origin/main...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

## Read first

- Touches: `crates/adapter-snmp/src/` (the reader, `mib.rs`, `simulator.rs`, `fuzzing.rs`),
  `crates/adapter-snmp/tests/forwarding.rs`, `crates/adapter-snmp/tests/fuzz/`,
  `crates/adapter-snmp/tests/fuzz_replay.rs`, `crates/fuzz/`, `crates/app/tests/run.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/API-forwarding-and-resolution-entries.md` clauses 8, 10, 11, 15, 16;
  `docs/adr/OPS-rust-toolchain-gated-by-nuc.md` clauses 10, 14.
- RFC 4363 for `dot1qTpFdbTable`, `dot1qTpFdbPort`, `dot1qTpFdbStatus`, `dot1qVlanCurrentTable`,
  and `dot1qVlanFdbId`: read each arc and index from the RFC text.
- The golden path: ticket 01's reading of BRIDGE-MIB, and the existing fuzz targets with their
  seeds.
- The seam: the reader through its tests against the agents.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/01-a-learned-mac-address-founds-an-endpoint.md

## Mode

unattended once API-forwarding-and-resolution-entries is accepted. The conditions of
NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 6, a search and `nuc gate` the last.
- The scope is the reader of one adapter, its simulator, and two fuzz targets. A wrong result
  costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). It does not read a table per VLAN, which would
  touch the
  credentials of a job. One open ticket, worked in sequence.
- A wrong result shows as a wrong VLAN or status in the tests, or a run's endpoints missing.
  Criteria 1 and 2, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where
  API-forwarding-and-resolution-entries is still proposed, where the RFC text names an object
  differently from the ADR, where a fuzz target needs a change of the toolchain ADR, or where
  `nuc gate` is still red after three attempts at one cause.
