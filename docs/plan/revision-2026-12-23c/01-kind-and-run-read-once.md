# Ticket: The kind and the run of an observation are read through core-model alone

<!-- Filed by the design revision of 2026-12-23 (3). Logic written a second time, against
     API-lists-in-force-by-order clause 9. Evidence: the hand-off of ticket 01 of
     revision-2026-12-23b (#38) left `is_kind` in `crates/core-app/src/run.rs` by name; the
     *Enforcement* grep of that ADR looks for `fn run` and `fn is_kind` in `crates/mod-*/src`
     alone, so the closures that read the kind inline pass it. -->

## What to build

`core_model::Observation::is` and `Observation::run` (`crates/core-model/src/lists.rs`) are the
one reading of an observation's kind and run. Four places still read them by hand:

- `is_kind` in `crates/core-app/src/run.rs` (used by `Runner::take_in`), a copy of
  `Observation::is`;
- two closures in `crates/mod-discovery/src/lib.rs` that compare `k.name` and `k.version` (the
  neighbour reports of a run, and `failures`);
- the filter `o.source.as_ref().is_some_and(|s| s.run == input.run)` in the same file, a copy of
  `Observation::run`.

Each uses `Observation::is` or `Observation::run`. A test then fails where a crate outside
`core-model` compares the name and the version of a kind by hand, so the next copy is caught.

## Acceptance criteria

- [ ] Given the sources under `crates/*/src`, when the new test of `crates/app/tests/` reads them,
      then no file but `crates/core-model/src/lists.rs` compares a kind's name and version by
      hand, and the test fails on a copy put back into `crates/mod-discovery/src/lib.rs`.
- [ ] Given the suite of `crates/mod-discovery/` and `crates/app/tests/run.rs`, when it runs, then
      it passes unchanged.
- [ ] Given `Runner::query`, `Runner::run_job`, and `Gate` in `crates/core-app/src/run.rs`, when
      the diff is read, then none of them changed.

## Read first

- Touches: `crates/mod-discovery/src/lib.rs`, `crates/core-app/src/run.rs` (`is_kind` and
  `take_in` alone), `crates/app/tests/`
- ADRs: API-lists-in-force-by-order (clause 9 and its *Enforcement*), DEV-agent-harness-of-three
  (clause 11).
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

with the human: `crates/core-app/src/run.rs` holds the runner that opens and hands out
credentials, and whether DEV-agent-harness-of-three clause 11 binds `take_in` in that file is the
maintainer's to say (`.scratch/revision-questions.md`, question 1). Once he says it does not, the
ticket may run unattended, and stops when a criterion asks to change `Runner::query`,
`Runner::run_job`, or `Gate`.
