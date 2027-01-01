# Ticket: The reader decides in one place which rows of a cut table it read

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A candidate of the survey, logic written a second
     time and a concept spread over several files, with its evidence: the must-fix findings of
     round 1 of tickets 01 and 03, finding 2 of round 1 of ticket 02, the detour of ticket 03
     (aa814806, reverted by 2139c51f), and the stale header of forwarding.rs (finding 3 of round
     1 of ticket 02). -->

## What to build

Clause 21 of [API-bridge-and-resolution-entries](../../adr/API-bridge-and-resolution-entries.md)
is one rule: where a table of a list was cut off, the reader sends only the entries whose row of
that table it read. The SNMP reader writes that rule once per list, each time by hand:

- `vlans` in `crates/adapter-snmp/src/vlans.rs` takes two flags, `names_cut` and `current_cut`,
  and filters by them;
- `bridge_ports` in `crates/adapter-snmp/src/bridge_ports.rs` takes the flag `vlans_cut` and a
  closure `read` over three tables;
- `attached_ports` in `crates/adapter-snmp/src/aggregates.rs` tests the partner column's cut per
  row;
- `spanning_tree` in `crates/adapter-snmp/src/spanning_tree.rs` tests the map's row of the root
  port;
- `bridge` in `crates/adapter-snmp/src/forwarding.rs` joins the cuts of each list by a chain of
  `or`, a second time for each list.

`Query` also gained two fields, `aggregate_interfaces` and `interfaces_cut`, that the interface
step writes for the aggregate step alone. The cut of the interface table reached the aggregates
through them, and the first review of ticket 03 found it missing there. `bridge`, which reads
every table of the bridge and sends four lists, stands in the module of the forwarding entries.

After this ticket:

- `Table` of `crates/adapter-snmp/src/read.rs` answers whether a row of it was read, and the
  lists ask it instead of a flag of their own;
- one function gives the cut of a list from the tables it reads, and each list names its tables
  once;
- `bridge` stands in a module of the bridge's tables, and `forwarding.rs` keeps the forwarding
  entries alone;
- the aggregate step takes the interface table's types and cut as an argument, not as fields of
  `Query`.

The estimate is about 360 changed lines, within the 400 of
[NUC-large-work-is-planned §3](../../adr/NUC-large-work-is-planned.md), with little to spare:

- the move of `bridge` and its doc comment out of `forwarding.rs` into the module of the
  bridge's tables, rewritten on the way, about 105 removed and 95 added;
- `read.rs`: the answer of `Table` whether a row was read, the one function of a list's cut, and
  the two fields of `Query` gone, about 50;
- `vlans.rs`, `bridge_ports.rs`, `aggregates.rs`, and `spanning_tree.rs`: each list asks its
  tables, about 90 together;
- `lib.rs`, the module documentation, and the entry of `adapter-snmp` in
  `docs/ARCHITECTURE.md`, about 20.

A session whose diff passes the limit names it in the doubts of its hand-off, as clause 3
says; the move and the refactor are not cut apart, since the move alone would leave
`forwarding.rs` and the new module each holding a half of the rule this ticket makes one.

Nothing the reader sends changes: no observation, no failure, and no request.

## Acceptance criteria

- [ ] Given the tests of `crates/adapter-snmp/tests/` and the walk of tickets 01 and 08 of this
  revision, when they run after the change, then each passes unchanged.
- [ ] Given the change, when `git grep -n` runs over `crates/adapter-snmp/src` with the pattern
  `"names_cut\|current_cut\|vlans_cut\|interfaces_cut\|aggregate_interfaces"`, then it finds
  nothing.
- [ ] Given the change, when `git grep -n "fn bridge\b" crates/adapter-snmp/src/forwarding.rs`
  runs, then it finds nothing.
- [ ] Given the change, when the mutants sensor runs by hand on the lines it changes, then no
  mutant survives that the tests before the change caught; the hand-off shows the report.
- [ ] Given the module documentation and `docs/ARCHITECTURE.md`, when they name the module of the
  bridge's tables, then each names the new one, by the convention "A rule changes everywhere it
  is stated".
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `crates/adapter-snmp/src/read.rs`, `crates/adapter-snmp/src/forwarding.rs`,
  `crates/adapter-snmp/src/vlans.rs`, `crates/adapter-snmp/src/bridge_ports.rs`,
  `crates/adapter-snmp/src/aggregates.rs`, `crates/adapter-snmp/src/spanning_tree.rs`,
  `crates/adapter-snmp/src/lib.rs`, `crates/adapter-snmp/src/fuzzing.rs`, `docs/ARCHITECTURE.md`
  (the entry of `adapter-snmp`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each.
- [`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done): the suite is the
  contract; pin first, then change behind it.
- The backlog entry
  `docs/backlog/a-table-cut-off-in-a-later-column-sends-its-unread-values-by-default.md`, as
  context only: its fix changes behaviour and stays out of this ticket. The maintainer decided on
  2027-01-01 that it becomes a ticket only after this ticket and ticket 01 (point 37).

## Blocked by

- docs/plan/revision-2027-01-01/01-a-cut-of-any-bridge-table-leaves-each-list-it-feeds-incomplete.md
- docs/plan/revision-2027-01-01/08-the-walk-of-the-cuts-reaches-the-aggregate-ports.md

## Mode

unattended:

- the tests of main and the walk of tickets 01 and 08 decide it, each unchanged;
- a wrong result costs one revert, since the change sends nothing new;
- it touches no credential code and no path the harness ADR keeps with the human;
- a test that fails, or a mutant the old tests caught that now survives, shows a wrong result;
- stop: where any existing test must change, or the change would alter an observation, a
  failure, or a request, the session writes where it stands into this file and hands off.
