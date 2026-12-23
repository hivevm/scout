# Ticket: Fail the lints on an iteration over a hash map or set

<!-- Filed by the design revision of 2026-12-23. A mistake a check would have caught. Evidence:
     finding 2 of the second review of ticket 04 of snmp-discovery, fixed by f2f10d6 "a device's
     latest run is the run it was last observed in": the latest run was picked in the order of a
     HashMap, so where two runs ended at the same time a link was confirmed in one run and stale in
     the next. -->

## What to build

A domain module must derive the same results from the same input
(ARC-derivers-read-their-earlier-results §5). An iteration over a `HashMap` or `HashSet` whose
order reaches a result breaks that, and no test saw it until a reviewer ran a case a hundred
times. Clippy names such an iteration with the lint `iter_over_hash_type`. The session confirms the
lint's name and behaviour on the pinned toolchain before it relies on it.

Turn the lint on for the core crates, `core-model`, `core-app`, and `mod-*`, in the manifest
where the workspace sets its lints, so `scripts/check-build.sh` fails on it. Each iteration it
reports today is either rewritten over a `BTreeMap`, a sorted `Vec`, or a lookup, or allowed in
place with the reason its order reaches no result.

## Acceptance criteria

- [ ] Given a core crate with a `for` loop over a `HashMap` whose order reaches the result, when
      `scripts/check-build.sh` runs, then it fails, as seen once by adding such a loop.
- [ ] Given the tree after the change, when `scripts/check-all.sh` runs, then it passes, and each
      `allow` of the lint names its reason beside it.
- [ ] Given the suites of the crates as they stand, then they pass without a changed test.

## Read first

- Touches: `Cargo.toml` (`[workspace.lints.clippy]`), the `Cargo.toml` of the core crates,
  `crates/mod-topology/src/lib.rs`, `crates/mod-discovery/src/lib.rs`
- ADRs: [OPS-rust-toolchain §5](../../adr/OPS-rust-toolchain.md),
  [ARC-derivers-read-their-earlier-results §5](../../adr/ARC-derivers-read-their-earlier-results.md).

## Blocked by

- None (can start immediately)

## Mode

unattended

- A test decides it: the check fails on the added loop and passes on the tree.
- Its scope is the lint configuration and the loops it reports; a wrong result costs one revert.
- It touches no credential code (DEV-agent-harness).
- A wrong result shows as a red `scripts/check-build.sh` or a changed test.
- Stop: when the lint does not exist on the pinned toolchain, or reports more than ten loops, the
  session stops, writes what it found here, and hands off.
