# Ticket: The test of size holds no ranges that share one address, and no three in a chain

<!-- Filed on 2026-12-27 from the backlog entry
     the-test-of-size-holds-no-ranges-that-share-one-address-and-no-three-in-a-chain, by the
     maintainer's triage of that day, without a spec. The review of ticket 02 of
     revision-2026-12-26 found the two mutants. -->

## What to build

`size` of `core-app` counts the addresses that the ranges of a scope hold together, each address
once where ranges overlap. The start of a run holds each start range within the allowed ranges by
it. Two edits to `size` survive the suite of `core-app` alone; only the tests of `app` catch them:

- The overlap test `range.first() <= last.last()` changed to `<`: two ranges that share exactly
  one address count it twice. `10.0.0.0`–`10.0.0.9` with `10.0.0.9`–`10.0.0.18` then yields 20,
  not 19. The existing case of neighbours touches without sharing an address.
- `reach = Some(range)` changed to `reach = reach.or(Some(range))`: the reach never advances, so a
  third range that overlaps the second counts whole. `10.0.0.0`–`10.0.0.9`,
  `10.0.0.5`–`10.0.0.14`, and `10.0.0.12`–`10.0.0.20` then yield 24, not 21. No case has three
  ranges.

A third edit, `range.last() <= last.last()` changed to `<`, is equivalent: the workspace passes
under it.

The session adds two IPv4 cases to `ranges_count_each_address_once`, one for each edit, so that
the test of `size` itself decides both. `size` does not change, nor does any existing case.

## Acceptance criteria

- [ ] Given `ranges_count_each_address_once`, when it runs, then it holds a case of
  `10.0.0.0`–`10.0.0.9` with `10.0.0.9`–`10.0.0.18` that yields 19, and a case of
  `10.0.0.0`–`10.0.0.9`, `10.0.0.5`–`10.0.0.14`, and `10.0.0.12`–`10.0.0.20` that yields 21, and
  it passes.
- [ ] Given the overlap test of `size` changed to `range.first() < last.last()`, when
  `cargo test -p core-app` runs, then `ranges_count_each_address_once` fails.
- [ ] Given the assignment of `size` changed to `reach = reach.or(Some(range))`, when
  `cargo test -p core-app` runs, then `ranges_count_each_address_once` fails.
- [ ] Given the change, when `git diff <base> -- crates/core-app/src/core.rs` runs, then it shows
  added lines inside `ranges_count_each_address_once` alone, and no removed line.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/core-app/src/core.rs`, the test `ranges_count_each_address_once` alone.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/core-app/src/core.rs`. The test cites API-rest-on-axum-with-tokens, which decides the
  limit on the size of a scope that `size` serves.
- `size` in `crates/core-app/src/core.rs`, read only; its caller, the start of a run in
  `crates/core-app/src/run.rs`, read only.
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
  than 19 or 21 for the two cases, where a case would need `size` to change, or where the checks
  stay red after three attempts.
