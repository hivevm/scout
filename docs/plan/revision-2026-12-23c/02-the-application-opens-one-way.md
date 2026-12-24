# Ticket: The application opens one way, and its tests pass their seams to it

<!-- Filed by the design revision of 2026-12-23 (3). An interface that widened: four public
     constructors where production calls one. Evidence: must-fix 1 of the review of ticket 07 of
     snmp-discovery (#29), since `App::open` discards nothing and ticket 10 had to be told to wire
     through `App::open_with_dispatch`; finding 8 of the review of ticket 10 (#31), the untested
     503 of `App::open` and its `Runs` without a collector, which cost a test and a reshaped
     `Api::opened` in `crates/app/tests/rest.rs`. -->

## What to build

`App` in `crates/app/src/lib.rs` has four public constructors over one private `open_with`:

- `open_with_collector`, the only one `scout serve` calls (`crates/app/src/serve.rs`);
- `open`, `open_with_clock`, and `open_with_dispatch`, called by tests alone.

`open` and `open_with_dispatch` build an application whose runs refuse with 503 while its keyring
discards nowhere, or through a dispatch no run uses. No decision asks for these combinations.

The application opens one way, the way production opens it. A test passes what it replaces, the
clock or the collector, through one builder or one settings value, so that no public constructor
exists for a test alone and no application is built half wired.

## Acceptance criteria

- [ ] Given `crates/app/src/lib.rs`, when its public items are read, then one constructor opens an
      application, and `scout serve` calls it.
- [ ] Given an application opened by a test without a collector of its own, when it starts a run,
      then the run is dispatched to the collector the test passed; `RunError::NoCollector` and its
      503 are gone, or a test of `crates/app/tests/` reaches them.
- [ ] Given a replacement or deletion of a credential in every way an application opens, when it
      commits, then the keyring discards through the gate of the runs, as
      `a_replacement_and_a_deletion_each_discard_what_the_scan_dispatch_keeps` holds today.
- [ ] Given the suite of `crates/app/tests/`, when it runs, then it passes, each changed helper
      with its reason in the hand-off.

## Read first

- Touches: `crates/app/src/lib.rs`, `crates/app/src/serve.rs`, `crates/app/tests/rest.rs`,
  `crates/app/tests/run.rs`, `crates/app/tests/sqlite.rs`, `crates/app/tests/key.rs`,
  `crates/app/tests/lists.rs`
- ADRs: SEC-credentials-sealed-in-sqlite (the wiring in `crates/app/`, clause 13),
  ARC-collector-between-core-and-protocols, ARC-synchronous-core (clause 5),
  DEV-agent-harness-of-three (clause 11).
- Sensor: the mutants sensor (OPS-mutants-on-the-diff) reports each arm no test reaches.
- Golden path: `crates/app/tests/golden_path.rs`.

## Blocked by

<!-- Ticket 20 changes how the keyring reaches the gate, which this ticket wires. -->

- docs/plan/snmp-discovery/20-the-keyring-closes-the-gate-before-it-writes.md

## Mode

with the human: the constructors wire the keyring's discard to the gate, code that hands out
credentials (DEV-agent-harness-of-three clause 11).
