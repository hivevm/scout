# Ticket: A test counts ranges that overlap across the IPv4-mapped block

<!-- Filed on 2026-12-26 by the design revision of the spec mapped-addresses, without a spec.
     Made from the backlog entry "No test counts ranges that overlap across the IPv4-mapped
     block", under docs/backlog/ by the slug of that title, which the commit that files this
     ticket deletes. Evidence: the *Unsure* of the hand-off of ticket 01 of mapped-addresses,
     where only a probe of review round 1 held the count. -->

## What to build

`size` in `crates/core-app/src/core.rs` counts the addresses of a scope's allowed ranges, each
address once where ranges overlap. The core refuses a scope above 65,536 addresses with it
(API-rest-on-axum-with-tokens §13). Two ranges that overlap count by the range from the end of
the earlier one to the end of the later one, less 1.

Since ticket 01 of mapped-addresses, `AddressRange::size` of a range of IPv6 across the
IPv4-mapped block `::ffff:0:0/96` skips the block. The count of `core-app` stays right while no
end of a range lies in the block, which `AddressRange::new` keeps. Review round 1 of that ticket
held it against the count of the union for five sets of ranges, and each agreed. No test in the
tree decides it.

The session adds cases to `ranges_count_each_address_once`, each with two ranges of IPv6 that
overlap across the block, and each expecting the count of their union without the block:

- two ranges that overlap and both span the block;
- a range that spans the block and a range that ends below it and overlaps the first;
- a range that spans the block and a range that starts above it and overlaps the first;
- a range that spans the block and holds a second range that spans it too.

The session derives each expected count by hand from the ends, and writes it as a literal. It
changes no line outside the test module.

## Acceptance criteria

- [ ] Given each set of ranges of *What to build*, when `size` counts it, then it yields the
  number of addresses of the union outside the block, as the test writes it.
- [ ] Given the existing cases of `ranges_count_each_address_once`, when the change lands, then
  none of their lines changes.
- [ ] Given the tree after the change, when `git diff --stat origin/main...HEAD -- crates/`
  reads it, then only `crates/core-app/src/core.rs` changes, and only inside `mod tests`.
- [ ] `scripts/check-all.sh` passes.

## Read first

- Touches: `crates/core-app/src/core.rs` (`size` and its test).
- `AddressRange::size` and `spans_the_mapped_block` in `crates/core-model/src/scope.rs`, and its
  tests `a_range_across_the_ipv4_mapped_block_skips_it` and
  `the_whole_ipv6_space_holds_no_ipv4_address`.
- The test cites `API-rest-on-axum-with-tokens`, as it does today.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides criterion 1, the diff criteria 2 and 3, and the checks criterion 4.
- The scope is one test of `core-app`. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR,
  proposed or accepted, and not the specification (DEV-agent-harness-of-three §1). It touches no
  code that stores, encrypts, decrypts, assigns, or hands out credentials
  (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9).
- A wrong expected count shows as a failing case, which the session checks against its count by
  hand. A wrong case that passes shows in the review, which recounts each case from its ends. The
  revert undoes it.
- Stop: the session writes what it found here and hands off where a case fails against the
  count by hand. That is a defect of `size`, and its fix is a ticket of its own. It hands off too
  where a line outside `mod tests` of `core.rs` would have to change, or where the checks stay
  red after three attempts.
