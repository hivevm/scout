# Ticket: The kind and the run of an observation are read through core-model alone

<!-- Filed by the design revision of 2026-12-23 (3). Logic written a second time, against
     API-lists-in-force-by-order clause 9 in `mod-discovery`, and the same logic written again in
     `core-app` and `collector`. Evidence: the hand-off of ticket 01 of
     revision-2026-12-23b (#38) left `is_kind` in `crates/core-app/src/run.rs` by name; the
     *Enforcement* grep of that ADR looks for `fn run` and `fn is_kind` in `crates/mod-*/src`
     alone, so the closures that read the kind inline pass it. -->

## What to build

`core_model::Observation::is` and `Observation::run` (`crates/core-model/src/lists.rs`) are the
one reading of an observation's kind and run. Five places still read them by hand:

- `is_kind` in `crates/core-app/src/run.rs` (used by `Runner::take_in`), a copy of
  `Observation::is`;
- two closures in `crates/mod-discovery/src/lib.rs` that compare `k.name` and `k.version` (the
  neighbour reports of a run, and `failures`);
- `is_failure` in `crates/collector/src/lib.rs`, which compares the pair `(name, version)` with
  `kinds::FAILURE`, a copy of `Observation::is` in another form;
- the filter `o.source.as_ref().is_some_and(|s| s.run == input.run)` in
  `crates/mod-discovery/src/lib.rs` (`reports`), a copy of `Observation::run`. The ticket first
  placed it in `crates/collector/src/lib.rs`, where no such filter stands.

Each uses `Observation::is` or `Observation::run`. A test then fails where a crate outside
`core-model` compares the name and the version of a kind by hand, so the next copy is caught.

## Acceptance criteria

- [ ] Given the sources under `crates/*/src`, when the new test of `crates/app/tests/` reads them,
      then no file but `crates/core-model/src/lists.rs` compares a kind's name and version by
      hand, as two comparisons or as a pair, and the test fails on a copy of either form put back
      into `crates/mod-discovery/src/lib.rs`.
- [ ] Given the suite of `crates/mod-discovery/` and `crates/app/tests/run.rs`, when it runs, then
      it passes unchanged.
- [ ] Given `Runner::query`, `Runner::run_job`, and `Gate` in `crates/core-app/src/run.rs`, when
      the diff is read, then none of them changed.

## Read first

- Touches: `crates/mod-discovery/src/lib.rs`, `crates/core-app/src/run.rs` (`is_kind` and
  `take_in` alone), `crates/collector/src/lib.rs` (`is_failure` alone), `crates/app/tests/`
- ADRs: API-lists-in-force-by-order (clause 9 and its *Enforcement*), DEV-agent-harness-of-three
  (clause 11).
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

unattended. The maintainer decided on 2026-12-23 that DEV-agent-harness-of-three clause 11 binds
by function. In `crates/core-app/src/run.rs` it binds `Runner::query`, `Runner::run_job`, and
`Gate`, and the third criterion forbids any change to them. The conditions of
NUC-large-work-is-planned §10:

- Tests decide the criteria: the new test of `crates/app/tests/`, and the suites of
  `mod-discovery` and `crates/app/tests/run.rs` unchanged. The review reads the third criterion
  in the diff.
- The scope is isolated: five readings replaced by calls into `core-model`, and one test. A wrong
  result costs one revert of the pull request.
- It touches no function that clause 11 keeps with the maintainer. From its claim it counts as
  one of the three open tickets of clause 9.
- A wrong result shows as a suite that fails, as a new test that passes on a copy put back, or as
  a diff of `Runner::query`, `Runner::run_job`, or `Gate`, which the review reads for. A revert of
  the pull request undoes it. `scripts/check-all.sh` green with the new test proves it right.
- The stop: the session leaves its state here and hands off when a criterion or a failing test
  asks to change `Runner::query`, `Runner::run_job`, `Gate`, or any function of `run.rs` but
  `is_kind` and `Runner::take_in`, or any function of `crates/collector/src/lib.rs` but
  `is_failure`, or after two attempts at a criterion that fail.
