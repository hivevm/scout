# Ticket: The contract holds a waiting merge across pruning, and a device filter in every scope

<!-- Filed on 2026-12-28 from the backlog entries
     no-test-holds-that-a-merge-by-hand-waiting-for-its-other-side-outlasts-pruning and
     no-test-holds-that-the-device-filter-of-locations-and-moves-without-a-scope-matches-each-scope,
     by the maintainer's triage of that day (point 8, two quick wins in one ticket, since both add
     a case to the same file), without a spec. The review of ticket 04 of triage-2026-12-27d and
     the review of ticket 08 of endpoints-from-mac-and-arp-tables found them. The line numbers
     stand here as on c6b5a26. -->

## What to build

The shared contract of the repository port, `core_app::repository_contract!`, misses two cases.
Neither hides a defect today. Each holds a rule that a later change could break with every test
green.

- **A merge by hand that waits for its other side outlasts pruning.** A merge by hand whose other
  side no device holds yet waits until a device holds it, which may be long after the retention
  (`a_stored_merge_by_hand_joins_the_device_of_its_other_side_once_it_appears`,
  `crates/mod-inventory/tests/identity.rs:2349`). API-derive-per-wave §8 keeps it: pruning keeps
  the latest stored state of each subject and kind in each scope, however old. The REST adapter
  stores a correction as a complete list of one (`crates/adapter-rest/src/correction.rs:70-78`),
  and `prune` of `crates/adapter-sqlite/src/lib.rs` (`:319`) keeps the last complete list of each
  key. No test holds this for a correction: `pruning_keeps_the_lists_in_force`
  (`crates/core-app/src/contract.rs:1036`) stores lists of components alone, and the pruning tests
  of `crates/adapter-sqlite/tests/sqlite.rs` and `crates/app/tests/sqlite.rs` store no correction.
  The session adds a case to the `@pruning` list of the contract (`:80-82`): it stores a correction
  of the kind `inventory.correction/1` as the REST adapter does, a merge whose other side nothing
  holds, prunes past the retention, then stores a sighting of the other side, and reads the
  observations the derivation gets. The correction is still among them. The cases of pruning run
  against every adapter that prunes, `adapter-sqlite` today
  (`crates/adapter-sqlite/tests/repository.rs:47-51`); the memory adapter prunes nothing and runs
  none of them.
- **The device filter of locations and moves without a scope matches each scope.**
  `LocationFilter` (`crates/core-app/src/ports.rs:322`) says that without `scope` its `device`
  matches that identifier in every scope. `locations_and_moves_are_stored_and_listed`
  (`contract.rs:1443`) filters by the device alone (`:1506-1517`), but stores that device in the
  scope `lab` only, and so does the REST test `the_locations_are_filtered_by_a_device`
  (`crates/app/tests/rest.rs:2010`). The session adds a case to the list of `@cases` (`:47-76`),
  like `an_end_without_a_scope_matches_in_every_scope` (`:1653`) for links: it stores latest
  locations and moves of one device identifier in two scopes, beside another device, and lists them
  by the device alone and by the device with each scope.

The port, the adapters, and the routes do not change. A REST test of the same is out of scope: the
route passes the filter to the port, and the contract holds the port.

## Acceptance criteria

- [ ] Given a stored correction that merges a held identifier with one no device holds, stored as
  a complete list of one, older than the retention, when the repository prunes everything older
  than now and then a sighting of the other side is stored, then the derivation of the scope reads
  the correction.
- [ ] Given the case of the first criterion against a `prune` changed by hand to drop every
  observation older than the retention, when it runs, then it fails: the case is seen to fail
  before it is kept, and the change of `prune` is reverted.
- [ ] Given latest locations and moves of one device identifier in the scopes `lab` and `branch`,
  and of another device in `lab`, when they are listed by a `LocationFilter` with that device and
  no scope, then the result holds those of both scopes and none of the other device.
- [ ] Given the same, when they are listed by that device and the scope `lab`, then the result
  holds those of `lab` alone.
- [ ] Given the case of the third criterion against a filter changed by hand to read the device
  in the first scope only, when it runs, then it fails, and the change is reverted.
- [ ] Given the change, when the contract runs against `adapter-memory` and `adapter-sqlite`,
  then every case passes, the new ones among them.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/core-app/src/contract.rs` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/src/contract.rs`: `repository_contract!` (`:45-104`),
  `pruning_keeps_the_lists_in_force` (`:1036`), `locations_and_moves_are_stored_and_listed`
  (`:1443`), and `an_end_without_a_scope_matches_in_every_scope` (`:1653`).
- Read only: `LocationFilter` and the `Repository` port in `crates/core-app/src/ports.rs`; `prune`
  in `crates/adapter-sqlite/src/lib.rs`; the correction the REST adapter builds in
  `crates/adapter-rest/src/correction.rs`; `crates/adapter-sqlite/tests/repository.rs` and
  `crates/adapter-memory/tests/repository.rs`, how each runs the contract.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/core-app/src/contract.rs`; API-derive-per-wave §8 and API-lists-in-force-by-order, which
  the cases cite with `// Verifies:`.
- The glossary: *Alias*, *Location*, *Scope*.
- The golden path: `an_end_without_a_scope_matches_in_every_scope` and
  `pruning_keeps_the_lists_in_force`.
- The seam: the repository contract, run by each adapter's `repository.rs`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The contract decides criteria 1, 3, 4, and 6. The changes of criteria 2 and 5, made by hand and
  reverted, decide them. `git diff --stat` decides criterion 7, and the gate criterion 8.
- The scope is one file of tests. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red contract, a new case that stays green against the changed
  `prune` or filter, or a line outside the contract. The revert undoes it. The new cases, green
  against both adapters and red against each change by hand, prove it right.
- Stop: the session writes what it found here and hands off where a new case fails against an
  adapter as it stands, since that is a defect for the backlog and not for this ticket; where the
  case of the waiting merge needs the derivation of `mod-inventory` in `core-app`; where a port, an
  adapter, or a route would have to change; or where the checks stay red after three attempts.
