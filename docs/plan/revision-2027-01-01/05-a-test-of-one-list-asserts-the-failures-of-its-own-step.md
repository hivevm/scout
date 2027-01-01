# Ticket: A test of one list asserts the failures of its own step

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A cost of the work: must-fix 1 of round 2 of the
     change before ticket 02 (#192), the maintainer's approvals of changed tests of main in points
     23, 24, 25, and 27 of the decisions of 2026-12-31, the stop of ticket 03 in round 2, and its
     detour aa814806, reverted by 2139c51f. -->

## What to build

Several tests of `crates/adapter-snmp/tests/` assert the whole set of failures a batch sends, such
as `a_table_cut_off_by_a_timeout_is_marked_incomplete` of `inventory.rs` and the eight tests of a
cut VLAN table or bridge port map that point 25 names. Each list G-11 added sent one more failure on
the same cut. So the change before ticket 02 and each of tickets 02 and 03 had to change tests of
main, and each change waited for the maintainer:

- the plan of ticket 02 was reworked before it started, since its criteria could not all hold;
- ticket 03 first chose a weaker rule to keep two tests green, and then reverted it;
- four decisions of the maintainer approved twelve changed tests of main.

The next list that reads an existing table, such as a router's neighbours for G-12, meets the
same tests again.

After this ticket each of these tests asserts the failures of the steps its rule decides, and
nothing about the failures of other steps. The tests whose rule is the count of failures itself,
those of clause 21 of
[API-bridge-and-resolution-entries](../../adr/API-bridge-and-resolution-entries.md) ("For each
list a cut leaves incomplete"), keep the whole set.

The maintainer decided on 2027-01-01 (point 35 of the decisions) that the convention "A test of
one list asserts the failures of its own step" lands with the revision, and that this ticket may
narrow the existing tests of main that assert every failure of a batch, each only to the failures
of the steps its rule decides, except the tests of clause 21. The ticket waits for tickets 01 and
08 of this revision, whose walk of the cuts pins what the whole sets pinned before they narrow,
`crates/adapter-snmp/tests/aggregates.rs` included.

The estimate is about 200 changed lines, all in the tests: the six files hold 61 calls of
`failures`, of which about 30 assert the failures of a cut, each narrowed by about 6 lines
counted as removed and added; and a helper of `crates/adapter-snmp/tests/support/` that gives
the failures of one step, about 15.

## Acceptance criteria

- [ ] Given the tests of `crates/adapter-snmp/tests/` that assert every failure of a batch, when
  the session lists them, then the hand-off names each, with the rule it decides and whether it
  keeps the whole set.
- [ ] Given each test that does not keep it, when it runs after the change, then it asserts the
  failures of its own steps, each by its step, its reason, and whether the target answered.
- [ ] Given a reader that sends a failure of a new step on one of those cuts, made for the test
  by hand, when the changed tests run, then only the tests of clause 21 fail; the hand-off shows
  the run.
- [ ] Given the changed tests and the reader before the change, when the mutants sensor runs by
  hand on the reader's lines they cover, then no mutant survives that the tests caught before.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `crates/adapter-snmp/tests/inventory.rs`, `crates/adapter-snmp/tests/forwarding.rs`,
  `crates/adapter-snmp/tests/vlans.rs`, `crates/adapter-snmp/tests/bridge_ports.rs`,
  `crates/adapter-snmp/tests/aggregates.rs`, `crates/adapter-snmp/tests/spanning_tree.rs`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  clauses 6 and 21 of API-bridge-and-resolution-entries.
- [`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done): "Never weaken the
  suite to make it pass", and each changed test with its reason.
- `docs/CONVENTIONS.md`: "A test of one list asserts the failures of its own step".

## Blocked by

- docs/plan/revision-2027-01-01/01-a-cut-of-any-bridge-table-leaves-each-list-it-feeds-incomplete.md
- docs/plan/revision-2027-01-01/08-the-walk-of-the-cuts-reaches-the-aggregate-ports.md

## Mode

unattended, since the maintainer approved the change of these tests of main in advance (point
35):

- the tests of criteria 3 and 4 decide it, beside the walk of tickets 01 and 08, which stays
  unchanged;
- a wrong result costs one revert of the changed tests;
- it touches no credential code and no path the harness ADR keeps with the human;
- the reader with a failure of a new step, and the mutants sensor, prove it right;
- stop: where a test would change beyond narrowing its assertion to the failures of the steps
  its rule decides, where a test of clause 21 would change, or where the session cannot tell
  whether a test is one of clause 21, the session writes the test and its proposal into this file
  and hands off.
