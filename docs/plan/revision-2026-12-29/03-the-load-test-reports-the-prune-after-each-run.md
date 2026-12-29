# Ticket: The load test reports the prune after each run

<!-- Filed on 2026-12-29 by the design revision of the feature spec subject-data-lifetime. A review
     finding of the work in scope and a decision it leaves open: the maintainer decided that the
     next load test measures the cost of the end of a subject against Q-5, and the load test cannot
     see that cost. -->

## What to build

Each prune now first ends every subject whose last answer is older than the retention (clause 34
of [API-subject-data-ends-after-absence](../../adr/API-subject-data-ends-after-absence.md)). To
find them, it groups every observation that is not a correction by hand by its subject. Round 1
of the review of ticket 01 named that cost and the memory of the step to schema version 10
(finding 6). The hand-off of #146 lists the cost against Q-5 as not confirmed. On 2026-12-28 the
maintainer accepted the cost, and decided that the next load test measures it (point 6 (4) of the
decisions on the plan).

`scripts/load-test.sh` reports per run its duration, the devices per second, and the size of the
database. The server prunes after the run's status reads completed, so the duration leaves the
prune out, and nothing else in the report shows it. The next load test so cannot measure what
the maintainer asked of it.

After this ticket the report gives, per run, how long the prune and the derivation after it took.
The session chooses how the script learns it, such as a line the server logs once a prune after a
run completes. A new line of the server is behaviour and ships with a test.

The step to schema version 10 runs once per database and is out of scope.

## Acceptance criteria

- [ ] Given `scripts/test-load-test.sh` and its stubs, when it runs, then the report it checks
  gives for each run the time of the prune and the derivation after it.
- [ ] Given a run of `scripts/load-test.sh --devices 50`, when it completes, then its report holds
  that time for both runs; the hand-off shows the report.
- [ ] Given whatever the server adds for the script to read, when the tests of `app` run, then a
  test decides it, with a clock the test supplies.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/load-test.sh`, `scripts/test-load-test.sh`, `scripts/fixtures/`,
  `crates/app/src/run.rs`, `crates/app/tests/`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
- Q-5 of `docs/SPECIFICATION.md`.
- The header of `scripts/load-test.sh`, and `docs/CONVENTIONS.md`: "A test decides by what it
  sees, never by the clock".
- The one function in `crates/app/src/` that runs the prune and the derivation after it,
  which ticket 02 of this revision made, and which is where the time is taken.

## Blocked by

- docs/plan/revision-2026-12-29/02-the-derivation-after-a-prune-derives-every-marked-scope.md

## Mode

with the human: a new line of the server's output is an interface the maintainer may want to
name.
