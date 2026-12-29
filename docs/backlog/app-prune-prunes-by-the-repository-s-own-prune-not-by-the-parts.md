# App::prune prunes by the repository's own prune, not by the parts'

**Observed:** `App::prune` and the driver share `run::prune_then_derive`, but each hands it a
prune of its own: the driver `Parts::prune`, `App::prune` the repository's own. No test can thus
make the prune of `App::prune` fail, and two things are held by reading alone: that `App::prune`
logs a prune that failed and still returns it (a mutant by hand that logs it and returns `Ok(0)`
passes every test of `app`), and that a failed prune derives nothing (a mutant by hand that
derives after it passes too; the driver's path cannot decide it without a race, since it logs
before it would derive). With `App::prune` on `Parts::prune`, a test hands a failing prune and a
marked scope, and checks the error returned, the one line logged, and the scope still marked.
The switch adds sends to the test channels in `crates/app/tests/sqlite.rs` that watch
`Parts::prune`. The review of ticket 02 of revision-2026-12-29 found it (findings 2 and 4,
question 1).

**Where:** `App::prune` in `crates/app/src/lib.rs`; `prune_then_derive` in
`crates/app/src/run.rs`; the tests of the prune in `crates/app/tests/sqlite.rs`.
