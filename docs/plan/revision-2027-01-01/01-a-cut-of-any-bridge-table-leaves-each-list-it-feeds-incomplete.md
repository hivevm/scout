# Ticket: A cut of any bridge table leaves each list it feeds incomplete

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A check to write: the rules of a cut table were the
     must-fix finding of round 1 of tickets 01 and 03, finding 2 of round 1 of ticket 02, and five
     decisions of the maintainer on the way (points 23 to 27 of the decisions of 2026-12-31). -->

## What to build

The SNMP reader reads the tables of a bridge and of its aggregates and sends five lists from
them: the forwarding entries, the VLANs, the bridge ports, the aggregate ports, and the spanning
tree. Several tables feed more than one list. Clause 21 of
[API-bridge-and-resolution-entries](../../adr/API-bridge-and-resolution-entries.md) decides what a
cut of a table does:

- each list the cut leaves incomplete sends a `collect.failure/1` of its own step;
- where a table of a list was cut off, the reader sends only the entries whose row of that table
  it read;
- where a VLAN table was cut off, the reader sends no bridge port.

Each ticket of G-11 tested the cuts its author thought of, one table and one row at a time. The
reviews found a cut nobody had tested in tickets 01, 02, 03, and 04: a cut VLAN table that sent a
status it never read, a cut before the port lists, a cut interface table that gave a complete
aggregate list, and a map cut before the root port. Each took a round of review, and four of them
a decision of the maintainer.

After this ticket one test walks the cuts instead, over the tables of the bridge. For each
column the reader reads for four of the lists, the forwarding entries, the VLANs, the bridge
ports, and the spanning tree, and for a cut after each row of a fixture of the simulator's
agents, it checks clause 21 against what the reader sends. A later list that reads a bridge
table joins the test by one line of its table of columns.

This ticket is the tracer bullet of the walk. Ticket 08 of this revision extends it to the
aggregate ports: the interface table, `dot3adAggPortTable`, `ifStackTable`, and a second device.
The walk over all five lists was estimated at about 500 changed lines, above the 400 of
[NUC-large-work-is-planned §3](../../adr/NUC-large-work-is-planned.md). This ticket's estimate
is about 340 lines, all in the new test file:

- the doc comment and the OIDs of the 14 columns, about 55;
- the fixture of one bridge, about 60;
- the table of columns with the lists each feeds, and the rule of which lists a cut leaves
  incomplete, about 60;
- the walk and its assertions of the failures and of completeness, about 50;
- the rows read of each entry of the four lists, and the VLAN cut, about 95;
- a helper shared with ticket 08 in `crates/adapter-snmp/tests/support/`, about 20.

The maintainer decided on 2027-01-01 (point 37 of the decisions) that the test holds two cases as
they stand. It expects the complete spanning tree of a `dot1dStpPortState` cut after its first row
(point 28 of the decisions, pinned by
`a_port_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered` of
`crates/adapter-snmp/tests/spanning_tree.rs`). It leaves out the forwarding entry whose later column
the cut did not reach, which the backlog entry named in criterion 2 holds. That entry becomes a
ticket only after this ticket and ticket 02 of this revision.

The test changes no code of the reader. Where it finds a cut the reader handles against clause
21, that finding is a defect, not a test to relax.

## Acceptance criteria

- [ ] Given the agents of the simulator serving a bridge with two VLANs, one trunk, and a
  spanning tree, when the test cuts each column the reader reads for the forwarding entries,
  the VLANs, the bridge ports, and the spanning tree after each of its rows, then for every cut
  each list that clause 21 leaves incomplete sends a failure of its own step, and every other
  list is complete and sends none. The spanning tree reads `dot1dStpPortState` only for whether
  it has a row, so a cut after its first row leaves the spanning tree complete.
- [ ] Given the same cuts, when the reader sends an entry of an incomplete list, then the test
  finds each of the entry's rows of the cut table among the rows the agent answered before the
  cut. A forwarding entry whose later column the cut did not reach is outside this criterion: the
  backlog entry `a-table-cut-off-in-a-later-column-sends-its-unread-values-by-default.md`
  holds it, and the test names that entry where it leaves the case out.
- [ ] Given a cut of any VLAN table, when the reader sends its lists, then it sends no bridge
  port.
- [ ] Given the test with the rule of one list taken out, such as the filter of the rows read in
  `crates/adapter-snmp/src/bridge_ports.rs`, when it runs, then it fails; the hand-off names the
  rule taken out and the case that failed.
- [ ] Given the change, when `nuc gate` runs, then it passes, and the time the test adds stays
  within ten seconds of the gate's run before it.

## Read first

- Touches: `crates/adapter-snmp/tests/` (a new test file), `crates/adapter-snmp/tests/support/`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  clauses 6 and 21 of API-bridge-and-resolution-entries.
- `docs/CONVENTIONS.md`: "A test's oracle is its own" and "A test decides by what it sees, never
  by the clock".
- The golden path: the cut tests of `crates/adapter-snmp/tests/bridge_ports.rs` and
  `crates/adapter-snmp/tests/spanning_tree.rs`, and the stalling agent of
  `crates/adapter-snmp/tests/support/`.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- a test decides each criterion, and the change adds a test file alone;
- a wrong result costs one revert of that file;
- it touches no credential code and no path the harness ADR keeps with the human;
- the mutation of criterion 4 proves it right, and the review notices a cut it leaves out;
- stop: where the test finds a cut the reader handles against clause 21, other than the
  forwarding case the criteria name, the session writes the cut and the failing case into this
  file, commits both on the branch, and hands off without a merge, since the fix changes the
  reader's behaviour and the maintainer decides it; stop as well where a case needs a timeout
  above the 300 ms the existing cut tests use, or where the walk cannot stay within the ten
  seconds of criterion 5.
