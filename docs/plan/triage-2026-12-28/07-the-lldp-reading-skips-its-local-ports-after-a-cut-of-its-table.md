# Ticket: The LLDP reading skips its local ports after a cut of its table

<!-- Filed on 2026-12-28 from the backlog entry
     the-lldp-reading-skips-its-local-ports-after-a-cut-of-its-table, by the maintainer's triage of
     that day (point 3, Q2 (b)), without a spec. The review of ticket 01 of
     endpoints-from-mac-and-arp-tables (round 2) found it. The line numbers stand here as on
     c6b5a26. -->

## What to build

Where `lldpRemTable` is cut off, the LLDP reading asks neither `lldpLocPortTable` nor
`lldpRemManAddrTable` (`Query::lldp`, `crates/adapter-snmp/src/neighbours.rs:27-51`), so that a
device that stopped answering costs no further wait of the timeout. The neighbours of the rows
read before the cut then carry their local port by its number alone, without its identifier and
description, and no management address. The forwarding reading does the other
(`Query::forwarding`, `crates/adapter-snmp/src/forwarding.rs:21-32`): it maps the rows read before a
cut of its table, since API-forwarding-and-resolution-entries §9 says the reader must map each
bridge port. The list stays incomplete by the cut either way.

The maintainer decided on 2026-12-28 that the difference stands (Q2 (b)): the LLDP reading keeps a
silent device cheap. The session makes the code say why and pins the behaviour:

- **The comment.** The comment at the cut (`neighbours.rs:36-37`) says why the LLDP reading leaves
  the two tables unasked after a cut, and that the forwarding reading maps its rows because a clause
  of API-forwarding-and-resolution-entries asks it to, while no clause asks it of the LLDP reading.
- **The pin.** A test of `crates/adapter-snmp/tests/neighbours.rs` lets an agent answer the first
  rows of `lldpRemTable` and then stall. The neighbours of the rows read carry their local port by
  its number alone and no management address, the list is incomplete, and the step `lldp` fails
  with the timeout. The existing test
  `an_lldp_neighbour_table_cut_off_leaves_the_local_port_and_address_tables_unasked` (`:662`) stalls
  the table at its first row, so it reads no neighbour, and it stays as it is.

The reading itself does not change.

## Acceptance criteria

- [ ] Given an agent that answers the first rows of `lldpRemTable`, local ports and management
  addresses that name them, and then stalls on `lldpRemTable`, when the collector reads it, then
  the LLDP list holds the neighbours of the rows read, each with its local port by its number alone
  and no management address, and is incomplete, and one failure names the step `lldp`.
- [ ] Given the same agent, when the collector reads it, then it asks neither `lldpLocPortTable`
  nor `lldpRemManAddrTable`.
- [ ] Given the reading changed by hand to ask both tables after a cut, when the new test runs,
  then it fails: it is seen to fail against that change, which is reverted.
- [ ] Given the change, when `git grep -n 'API-forwarding-and-resolution-entries' --
  crates/adapter-snmp/src/neighbours.rs` runs, then it finds the comment at the cut.
- [ ] Given the existing tests of `crates/adapter-snmp/tests/neighbours.rs`, when they run, then
  each passes unchanged.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/adapter-snmp/src/neighbours.rs`, `crates/adapter-snmp/tests/neighbours.rs`, and the
  deletion of this file, and nothing else; and the diff of
  `crates/adapter-snmp/src/neighbours.rs` changes comments alone.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/adapter-snmp/src/neighbours.rs`, the comment at the cut in `Query::lldp`
  (`:36-41`); `crates/adapter-snmp/tests/neighbours.rs`, beside
  `an_lldp_neighbour_table_cut_off_leaves_the_local_port_and_address_tables_unasked` (`:662`).
- Read only: `Query::forwarding` in `crates/adapter-snmp/src/forwarding.rs` and its comment
  (`:24-26`); `Agent::stalling` in `crates/adapter-snmp/tests/support/mod.rs` (`:157`);
  API-forwarding-and-resolution-entries §9.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
- The glossary: *Observation* (completeness), *Placeholder*.
- The golden path:
  `an_lldp_neighbour_table_cut_off_leaves_the_local_port_and_address_tables_unasked` and
  `a_local_port_the_local_port_table_has_no_row_for_keeps_its_number_alone` (`:449`).
- The seam: the collector against a simulated agent, by the support of the adapter's tests.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The tests decide criteria 1, 2, and 5, and the change made by hand criterion 3. `git grep`
  decides criterion 4, `git diff` criterion 6, and the gate criterion 7.
- The scope is one comment and one test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11); the community of
  the test is the support's fake. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a red test, a pin that passes against the change made by hand, a change
  of code beyond the comment, or a line outside the two files. The revert undoes it. The pin,
  green as the reading stands and red against the extra reads, proves it right.
- Stop: the session writes what it found here and hands off where the reading behaves otherwise
  than the backlog entry says, since that is a finding; where a clause of an ADR asks the LLDP
  reading for the local ports after a cut; where the support cannot stall after a given row
  without a change beyond the test; or where the checks stay red after three attempts.
