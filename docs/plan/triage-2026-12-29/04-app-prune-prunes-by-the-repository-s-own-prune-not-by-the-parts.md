# Ticket: App::prune prunes by the repository's own prune, not by the parts'

<!-- Filed on 2026-12-29 from the backlog entry
     app-prune-prunes-by-the-repository-s-own-prune-not-by-the-parts, by the maintainer's triage
     of that day (a quick win), without a spec. The review of ticket 02 of revision-2026-12-29
     found it (findings 2 and 4, question 1). The line numbers stand here as on ea144e91. -->

## What to build

`App::prune` (`crates/app/src/lib.rs:263-279`) and the driver share `run::prune_then_derive`
(`crates/app/src/run.rs:151-185`), but each hands it a prune of its own. The driver takes
`Parts::prune` (`lib.rs:94-96`, handed on at `:221-236`). `App::prune` takes the repository's own,
`|| self.repository.prune(self.retention)` (`:276`), and `App` keeps no prune of the parts
(`:178-185`). So no test can make the prune of `App::prune` fail, and two behaviours of
API-subject-data-ends-after-absence §35 are held by reading alone:

- that `App::prune` logs a prune that failed and still returns its error: a mutant by hand that
  logs it and returns `Ok(0)` passes every test of `app`;
- that a prune that failed derives nothing: a mutant by hand that derives after it passes too. The
  driver's path cannot decide it without a race, since it logs before it would derive.

The session puts `App::prune` on the prune of the parts and holds both behaviours by a test:

- **The switch.** `App` keeps the prune of the parts it opened with, and `App::prune` hands
  `prune_then_derive` that prune, as the driver does. Its documentation (`:263-274`) says so.
- **The test.** A test of `crates/app/tests/sqlite.rs` opens the application with a prune of the
  parts that fails, on a database that holds a marked scope, and calls `App::prune`. It holds the
  error returned, the one line logged by the log of the parts, and the scope still marked.
- **The watchers.** The switch adds sends to the test channels that watch `Parts::prune`, such as
  `watched` (`sqlite.rs:309-322`). A test that calls `App::prune` on watched parts reads or drains
  them, and keeps what it holds.

`prune_then_derive` and the driver's path do not change. No clause of an ADR changes: the ticket
implements API-subject-data-ends-after-absence §35 as it stands.

## Acceptance criteria

- [ ] Given parts whose prune fails with a `StoreError`, and a database with a marked scope, when
  `App::prune` runs, then it returns that error, the log of the parts holds exactly one line that
  names it, and the scope is still marked.
- [ ] Given that test, when it runs against `App::prune` of the base, then it fails: the run is
  seen to fail before the switch.
- [ ] Given the switch, when `App::prune` is changed by hand to log the failed prune and return
  `Ok(0)`, then the test fails; when it is changed by hand to derive after the failed prune, then
  the test fails. Both mutants are reverted.
- [ ] Given the change, when `cargo test -p app` runs, then every existing test of the prune
  (`sqlite.rs:335-703`) passes and keeps what it holds.
- [ ] Given the change, when `git grep -n 'self.repository.prune' -- crates/app/src/lib.rs` runs,
  then it prints nothing.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `crates/app/src/lib.rs`,
  `crates/app/tests/sqlite.rs`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/app/src/lib.rs`: `Prune` and `Parts` (`:66-120`), `App` (`:178-185`),
  `App::open` where it hands the parts on (`:188-250`), and `App::prune` (`:263-279`);
  `crates/app/tests/sqlite.rs`: `watched` and `after_the_run` (`:309-329`), the tests of the
  prune (`:335-703`), and a new test beside
  `a_prune_that_fails_leaves_the_run_completed_and_is_logged_once` (`:419`).
- Read only: `crates/app/src/run.rs`, `prune_then_derive` (`:151-185`);
  `docs/adr/API-subject-data-ends-after-absence.md`, clauses 34 and 35 (`:344-355`).
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  ARC-synchronous-core §4 and §5 for the driver.
- The glossary: *Scope*, *Observation*, *Server*.
- The conventions: `docs/CONVENTIONS.md`, on tests and their citations.
- The golden path: `a_prune_that_fails_leaves_the_run_completed_and_is_logged_once`, a prune of
  the parts that fails and a log that counts.
- The seam: `App::prune` through `Parts`, on a database of a temporary directory.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The new test decides criterion 1, and its run against the base criterion 2. The two mutants by
  hand decide criterion 3, the suite of `app` criterion 4, `git grep` criterion 5, `git diff`
  criterion 6, and the gate criterion 7.
- The scope is one method of `app` and its tests. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The keyring that
  `App` holds stays as it is. It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong result shows as a prune of `App::prune` that a test cannot make fail, a mutant that
  passes, an existing test that changes what it holds, or a line outside the two files. The revert
  undoes it. The new test, red on the base and green after, and both mutants caught prove it right.
- Stop: the session writes what it found here and hands off where `prune_then_derive` or the
  driver's path would have to change; where an existing test of the prune would have to hold
  something else than on the base; where the switch would touch the keyring or the credentials; or
  where the checks stay red after three attempts.
