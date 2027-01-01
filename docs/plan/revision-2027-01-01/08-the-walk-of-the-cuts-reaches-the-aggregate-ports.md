# Ticket: The walk of the cuts reaches the aggregate ports

<!-- Cut on 2027-01-01 from ticket 01 of this revision, whose walk over five lists was estimated
     above the 400 lines of NUC-large-work-is-planned §3. Its origin is ticket 01's: the cut of
     the interface table that gave a complete aggregate list (round 1 of ticket 03 of G-11). -->

## What to build

Ticket 01 of this revision walks the cuts of the tables of the bridge. After this ticket the
same walk covers the fifth list, the aggregate ports, and the tables that feed it: the interface
table, `dot3adAggPortTable`, and `ifStackTable`. Clause 21 of
[API-bridge-and-resolution-entries](../../adr/API-bridge-and-resolution-entries.md) decides what
a cut does, as in ticket 01. The interface table feeds the aggregate ports only where
`dot3adAggPortTable` has no row, so the walk runs over a second device that shows the aggregate
in `ifStackTable` alone. Each cut of ticket 01 then asserts the aggregate ports complete as well.

The review of ticket 03 of G-11 found a cut interface table that gave a complete aggregate list.
After this ticket the walk finds such a cut, and `Query`'s fields `aggregate_interfaces` and
`interfaces_cut`, which ticket 02 removes, are pinned first.

The estimate is about 160 changed lines, in the test file of ticket 01:

- the OIDs of the 12 columns, about 25;
- the aggregate of two ports in `dot3adAggPortTable` and the interface rows of the first
  device's fixture, and the second device, about 50;
- the lines of the table of columns and the rule of the interface table, about 30;
- the rows read of each aggregate port, and the walk of the second device, about 45;
- the doc comment, about 10.

The test changes no code of the reader. Where it finds a cut the reader handles against clause
21, that finding is a defect, not a test to relax.

## Acceptance criteria

- [ ] Given the bridge of ticket 01 with one aggregate of two ports in
  `dot3adAggPortTable`, and a second device that shows the same aggregate in
  `ifStackTable` alone, when the test cuts each column the reader reads for the five
  lists after each of its rows, the columns of ticket 01 and of the interface table
  included, then for every cut each of the five lists that clause 21 leaves incomplete
  sends a failure of its own step, and every other of the five is complete and sends
  none. The interface table feeds the aggregate ports only where `dot3adAggPortTable` has
  no row.
- [ ] Given the same cuts, when the reader sends an aggregate port of an incomplete list, then
  the test finds each of the port's rows of the cut table among the rows the agent answered
  before the cut.
- [ ] Given the test with the filter of the rows read in `crates/adapter-snmp/src/aggregates.rs`
  taken out, when it runs, then it fails; the hand-off names the case that failed.
- [ ] Given the cases of ticket 01, when the test runs after the change, then each passes,
  changed only in that it asserts the aggregate ports complete as well.
- [ ] Given the change, when `nuc gate` runs, then it passes, and the time the walk adds, with
  ticket 01's, stays within ten seconds of the gate's run before ticket 01.

## Read first

- Touches: the test file of ticket 01 under `crates/adapter-snmp/tests/`,
  `crates/adapter-snmp/tests/support/`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  clauses 6 and 21 of API-bridge-and-resolution-entries.
- `docs/CONVENTIONS.md`: "A test's oracle is its own" and "A test decides by what it sees, never
  by the clock".
- The golden path: the walk of ticket 01, and the cut tests of
  `crates/adapter-snmp/tests/aggregates.rs`.

## Blocked by

- docs/plan/revision-2027-01-01/01-a-cut-of-any-bridge-table-leaves-each-list-it-feeds-incomplete.md

## Mode

unattended, as ticket 01:

- a test decides each criterion, and the change extends a test file alone;
- a wrong result costs one revert of that change;
- it touches no credential code and no path the harness ADR keeps with the human;
- the mutation of criterion 3 proves it right, and the review notices a cut it leaves out;
- stop: where the test finds a cut the reader handles against clause 21, the session writes the
  cut and the failing case into this file, commits both on the branch, and hands off without a
  merge, since the fix changes the reader's behaviour and the maintainer decides it; stop as
  well where a case needs a timeout above the 300 ms the existing cut tests use, or where the
  walk cannot stay within the ten seconds of criterion 5.
