# Ticket: Start ranges outside the allowed ranges of the scope are refused

<!-- Filed by the design revision of 2026-12-23 (3). The system has moved past what G-1 and the
     glossary say. Evidence: finding 16 of the review of ticket 10 of snmp-discovery (#31), left
     under its *Doubts*. -->

## What to build

G-1 of `docs/SPECIFICATION.md` reads: "the system shall query every address in the run's start
ranges, which lie within the scope's allowed ranges and default to them". The glossary says the
same of a *Start range*. `POST /api/v1/runs` takes start ranges outside the allowed ranges, the
planner skips their addresses without a word, and the limit of 65,536 addresses is measured on
the start ranges as given. A run so started queries less than its start ranges name.

`Runner::begin` refuses start ranges that do not lie within the allowed ranges of the scope, and
the API answers that refusal with 422, naming the first range outside, as it answers start ranges
over the limit.

## Acceptance criteria

- [ ] Given a scope whose allowed range is `192.0.2.0/24`, when an operator starts a run with the
      start range `198.51.100.0/24`, then the API answers 422 with a message that names that
      range, and no run starts.
- [ ] Given a start range that lies in part within the allowed ranges, when the run starts, then
      it is refused the same way. A start range lies within when every address of it lies in an
      allowed range.
- [ ] Given start ranges within the allowed ranges, or none, when the run starts, then it runs as
      `crates/app/tests/run.rs` holds today.
- [ ] Given `Runner::query`, `Runner::run_job`, and `Gate`, when the diff is read, then none of
      them changed.

## Read first

- Touches: `crates/core-app/src/run.rs` (`Runner::begin` and its error alone),
  `crates/adapter-rest/src/routes.rs` (`start_run`), `crates/app/tests/run.rs`
- ADRs: API-rest-on-axum-with-tokens (clause 13, the 422 of a size), ARC-synchronous-core
  (clause 5), DEV-agent-harness-of-three (clause 11).
- Specification: G-1; glossary: *Start range*, *Allowed range*.

## Blocked by

- None (can start immediately)

## Mode

unattended. The maintainer decided on 2026-12-23 that DEV-agent-harness-of-three clause 11 binds
by function. In `crates/core-app/src/run.rs` it binds `Runner::query`, `Runner::run_job`, and
`Gate`, and the fourth criterion forbids any change to them. The conditions of
NUC-large-work-is-planned §10:

- Tests decide the criteria: new tests in `crates/app/tests/run.rs` for the refusal of a range
  outside and of one in part, and the suite of that file unchanged for the rest. The review reads
  the fourth criterion in the diff.
- The scope is isolated: one check in `Runner::begin`, its error, and its 422 in `start_run`. A
  wrong result costs one revert of the pull request.
- It touches no function that clause 11 keeps with the maintainer. From its claim it counts as
  one of the three open tickets of clause 9.
- A wrong result shows as a test that fails, as a run within the allowed ranges that is refused,
  or as a diff of `Runner::query`, `Runner::run_job`, or `Gate`, which the review reads for. A
  revert of the pull request undoes it. `scripts/check-all.sh` green with the new tests proves it
  right.
- The stop: the session leaves its state here and hands off when a criterion or a failing test
  asks to change `Runner::query`, `Runner::run_job`, `Gate`, or any function of `run.rs` but
  `Runner::begin` and its error, or any handler of `crates/adapter-rest/src/routes.rs` but
  `start_run`, or after two attempts at a criterion that fail.
