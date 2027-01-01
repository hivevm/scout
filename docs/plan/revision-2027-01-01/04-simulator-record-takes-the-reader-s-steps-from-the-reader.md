# Ticket: simulator record takes the reader's steps from the reader

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A candidate of the survey, logic written a second
     time, with its evidence: finding 5 of round 1 of ticket 01 (the backlog entry
     simulator-record-knows-no-failure-of-the-step-vlans.md, deleted by ticket 06), and the stop
     of ticket 06 on three tests of main (point 31 of the decisions of 2026-12-31). -->

## What to build

The SNMP reader names the step of each failure it sends by a private constant of its module,
`STEP` in `crates/adapter-snmp/src/vlans.rs` and its siblings, and `STEP_SYSTEM` to
`STEP_ADDRESSES` in `crates/adapter-snmp/src/read.rs`. `simulator record` refuses a failure whose
step it does not know, by its list `STEPS` in `crates/simulator/src/recording.rs`. That list
copies the reader's steps as literals. Ticket 01 of G-11 added the step `vlans` to the reader,
and the recording refused each failure of that step until ticket 06 copied four more literals.
Every new step of a later spec, such as a router's neighbours for G-12, meets the same gap.

After this ticket the reader gives its steps as one list, behind its feature `simulator`, which
`simulator` already enables. `STEPS` takes them from it beside the collector's own steps. A test
of the reader asserts that every step of a failure it sends stands in that list, so that a new
step that the list lacks fails a test of the reader, not a recording on the day of a device.

The kinds stay as they are: `simulator record` decides per kind what it makes up, a choice that
stays by hand.

The estimate is about 100 changed lines: the list of the steps behind the feature `simulator`
and the constants it names, about 35 over `lib.rs` and the modules that name a step; `STEPS` of
`recording.rs`, about 15; the test of criterion 1, about 50.

## Acceptance criteria

- [ ] Given the reader, when its failures of every step are sent in the tests of
  `crates/adapter-snmp/tests/`, then a test asserts that each step stands in the list the reader
  gives.
- [ ] Given that list with one step left out, when the test of criterion 1 runs, then it fails;
  the hand-off names the step.
- [ ] Given `crates/simulator/src/recording.rs`, when it is read, then `STEPS` names no step of
  the reader as a literal.
- [ ] Given the tests of `crates/simulator/tests/` and the recordings under
  `crates/simulator/recorded/`, when they run, then each passes unchanged, the recordings still
  a fixed point.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `crates/adapter-snmp/src/lib.rs`, the modules of `crates/adapter-snmp/src/` that name
  a step, `crates/adapter-snmp/tests/`, `crates/simulator/src/recording.rs`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  ARC-ports-and-adapters on what the feature `simulator` may give another crate.
- `docs/CONVENTIONS.md`: "A test's oracle is its own", which stays true for the agents of the
  simulator, not for this list.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- a test decides each criterion;
- a wrong result costs one revert, and the recordings' fixed point shows it;
- it touches no credential code and no path the harness ADR keeps with the human;
- the test of criterion 2 proves it right;
- stop: where a test of main must change, or the list would widen the public surface of
  `adapter-snmp` beyond its feature `simulator`, the session writes where it stands into this
  file and hands off.
