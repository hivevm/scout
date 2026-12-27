# Ticket: The test of size holds no range inside another before a third

<!-- Filed on 2026-12-27 from the backlog entry
     the-test-of-size-holds-no-range-inside-another-before-a-third, by the maintainer's second
     triage of that day, without a spec. Ticket 01 of triage-2026-12-27 found the two mutants
     with cargo-mutants, and its review ran both numbers. -->

## What to build

`size` of `core-app` counts the addresses that the ranges of a scope hold together, each address
once where ranges overlap. It skips a range that lies inside the reach and keeps the reach. Two
edits to `size` survive the suite of `core-app` alone:

- The guard of the arm for a range inside the reach, `range.last() <= last.last()`, replaced by
  `false`. The range inside then counts 0 but becomes the reach, and a later range that the wider
  one holds counts again. `10.0.0.0`–`10.0.0.20`, `10.0.0.2`–`10.0.0.5`, and
  `10.0.0.10`–`10.0.0.15` yield 21 on `size` and 27 under that edit. The whole workspace passes
  under it. No case has a range inside another followed by a third.
- `&&` changed to `||` in the overlap test, so that ranges of one family that neither overlap
  nor touch count as overlapping. `10.0.0.0`–`10.0.0.9` with `10.0.0.20`–`10.0.0.29` yield 20 on
  `size` and 30 under that edit. Only
  `start_ranges_outside_the_allowed_ranges_are_refused_with_the_range` of `app` catches it. No
  case has two ranges of one family with a gap between them.

The session adds two IPv4 cases to `ranges_count_each_address_once`, one for each edit, so that
the test of `size` itself decides both. `size` does not change, nor does any existing case.

## Acceptance criteria

- [ ] Given `ranges_count_each_address_once`, when it runs, then it holds a case of
  `10.0.0.0`–`10.0.0.20`, `10.0.0.2`–`10.0.0.5`, and `10.0.0.10`–`10.0.0.15` that yields 21,
  and a case of `10.0.0.0`–`10.0.0.9` with `10.0.0.20`–`10.0.0.29` that yields 20, and it
  passes.
- [ ] Given the guard `range.last() <= last.last()` of the first arm of `size` replaced by
  `false`, when `cargo test -p core-app` runs, then `ranges_count_each_address_once` fails.
- [ ] Given `&&` changed to `||` in the overlap test of `size`, when `cargo test -p core-app`
  runs, then `ranges_count_each_address_once` fails.
- [ ] Given the change, when `git diff <base> -- crates/core-app/src/core.rs` runs, then it shows
  added lines inside `ranges_count_each_address_once` alone, and no removed line.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/src/core.rs`, the test `ranges_count_each_address_once` alone.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/core-app/src/core.rs`. The test cites API-rest-on-axum-with-tokens, which decides the
  limit on the size of a scope that `size` serves.
- `size` in `crates/core-app/src/core.rs`, read only: the overlap test at `:199-201`, the guard
  at `:203`.
- The golden path: the cases of a shared address and of a chain of three in the same test, which
  ticket 01 of triage-2026-12-27 added, each with a comment that says what it decides.
- The seam: the unit test `ranges_count_each_address_once` in the same file.
- The mutants sensor, for the two edits by hand or by
  `cargo mutants -p core-app --file crates/core-app/src/core.rs`: OPS-mutants-as-declared-sensor.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The test decides criterion 1. The two edits made by hand and reverted, or the mutants run,
  decide criteria 2 and 3. `git diff` decides criterion 4, and the gate criterion 5.
- The scope is one unit test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red test, a mutant of the two that survives, or a changed line
  outside the test. The revert undoes it. The two failing runs under the edits prove it right.
- Stop: the session writes what it found here and hands off where `size` yields another number
  than 21 or 20 for the two cases, where a case would need `size` to change, or where the checks
  stay red after three attempts.
