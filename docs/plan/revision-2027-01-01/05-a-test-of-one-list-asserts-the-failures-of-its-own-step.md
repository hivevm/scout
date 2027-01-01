# Ticket: A test of one list asserts the failures of its own step

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A cost of the work: must-fix 1 of round 2 of the
     change before ticket 02 (#192), the maintainer's approvals of changed tests of main in points
     23, 24, 25, and 27 of the decisions of 2026-12-31, the stop of ticket 03 in round 2, and its
     detour aa814806, reverted by 2139c51f. -->

## What to build

Several tests of `crates/adapter-snmp/tests/` assert the whole set of failures a batch sends,
such as `a_table_cut_off_by_a_timeout_is_marked_incomplete` of `inventory.rs` and the eight tests
of a cut VLAN table or bridge port map that point 25 names. Each list G-11 added sent one more
failure on the same cut. So each of tickets 01, 02, and 03 had to change tests of main, which its
*Mode* stopped on, and each change waited for the maintainer:

- the plan of ticket 02 was reworked before it started, since its criteria could not all hold;
- ticket 03 first chose a weaker rule to keep two tests green, and then reverted it;
- four decisions of the maintainer approved twelve changed tests of main.

The next list that reads an existing table, such as a router's neighbours for G-12, meets the
same tests again.

After this ticket each of these tests asserts the failures of the steps its rule decides, and
no failure of a step it does not name. The tests whose rule is the count of failures itself,
those of clause 21 of
[API-bridge-and-resolution-entries](../../adr/API-bridge-and-resolution-entries.md) ("For each
list a cut leaves incomplete"), keep the whole set.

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

- None (can start immediately)

## Mode

with the human: the ticket changes tests of main, and the maintainer decides, test by test,
whether each keeps the whole set. The session lists the tests and its proposal first, and
changes none before the maintainer's answer.
