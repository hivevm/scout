# Ticket: A range that touches the IPv4-mapped block says what it holds

<!-- Cut from docs/plan/mapped-addresses/spec.md on 2026-12-26. Made from the backlog entry
     "An IPv6 range that touches the IPv4-mapped block is refused or holds mapped addresses",
     under docs/backlog/ by the slug of that title, which the commit that files this ticket
     deletes. The maintainer answered Q4 (b), and yes to the block as an exclusion, and Q5 (c) on
     2026-12-26: no stored scope holds a range that runs into or out of the block, so the SQLite
     adapter stays as it is. The maintainer answered on 2026-12-26 as well that a range across
     the block may be an allowed range under the limit, by a size that skips the block. -->

## What to build

An operator who writes a scope range or an exclusion that touches the IPv4-mapped block
`::ffff:0:0/96` gets an answer that says what the range holds.

- `AddressRange::new` in `crates/core-model/src/scope.rs` keeps refusing a range with one end in
  the block, as today.
- `parse_range` in `crates/adapter-rest/src/json.rs` names the reason in its 400 where an IPv6
  range has exactly one end in the block. The message names the text it read, says that it
  touches the IPv4-mapped block, and says to write its IPv4 range. Any other refused text keeps
  the message "… is no address, range, or prefix". `parse_run` reads the start ranges of a run
  through `parse_range` too, so a run's 400 names the reason the same way.
- A range that spans the block stays accepted. `AddressRange::addresses` skips the block, so it
  agrees with `AddressRange::contains`. It jumps from `::fffe:ffff:ffff` to `::1:0:0:0`, and
  walks none of the 2^32 addresses of the block on its way. `AddressRange::size` counts what
  `addresses` yields. So a spanning range as small as `::fffe:ffff:ffff-::1:0:0:1` holds three
  addresses and may be an allowed range under the limit of 65,536.
- The block written as a prefix, `::ffff:0:0/96`, stays the range `0.0.0.0` to `255.255.255.255`,
  so as an exclusion it keeps every IPv4 address out. That is intended. A test pins it.
- `docs/ARCHITECTURE.md`, the entry of `core-model`, gets one sentence: a range never holds the
  IPv4-mapped block, and one with an end in it is refused.

The assertion `assert_eq!(all.size(), u128::MAX)` of `a_range_counts_its_size_up_to_the_whole_space`
in `scope.rs` pins the old size of `::` to `ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff`. It becomes
`u128::MAX - 0xffff_ffff`, the whole space without the 2^32 addresses of the block. It is the one
existing assertion this ticket changes.

Out of scope: a stored scope whose range runs into or out of the block, and the SQLite adapter's
listing of every scope failing on it (the maintainer, Q5 c). Writing the scope again under its
name repairs it. Neither a zone in an address nor a link set by hand changes here.

## Acceptance criteria

- [ ] Given the range `::fffe:ffff:ffff-::1:0:0:1`, when it is built, then it is accepted, its
      addresses are `::fffe:ffff:ffff`, `::1:0:0:0`, and `::1:0:0:1`, its size is 3, and it holds
      neither `192.0.2.20` nor `::ffff:192.0.2.20`. A unit test of `scope.rs` decides it.
- [ ] Given the range `::` to `ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff`, when it is built, then
      it holds `2001:db8::1` and not `192.0.2.20`, and its size is `u128::MAX - 0xffff_ffff`. A
      unit test of `scope.rs` decides it.
- [ ] Given the REST adapter, when a scope is written with the range
      `::fffe:ffff:ffff-::1:0:0:1`, then the answer is 200. A test of `crates/app/tests/rest.rs`
      decides it. It answers 422 before the change.
- [ ] Given the existing test `a_range_that_runs_into_the_ipv4_mapped_block_is_none` of
      `scope.rs`, when the suite runs, then it passes unchanged. It pins what must stay.
- [ ] Given the REST adapter and a token of the role operate, when a scope is written with the
      exclusion `::/80`, or with the range `::fffe:ffff:ffff-::ffff:0.0.0.5`, or with the
      exclusion `::8000:0:0/81`, then each answer is 400, its `error` names the text it read and
      contains `IPv4-mapped`, and no scope is listed. A test of `rest.rs`,
      beside `a_scope_written_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses`, decides it.
- [ ] Given the REST adapter, when a scope is written with the range `10.0.0.1-::1`, then the
      answer is 400 and its `error` does not contain `IPv4-mapped`. The same test decides it. It
      passes before the change and pins what must stay.
- [ ] Given the REST adapter, when a scope is written with the range `192.0.2.0/24` and the
      exclusion `::/0`, then the answer is 200 and the listing names the exclusion
      `::-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff`. A test of `rest.rs` decides it. It passes
      before the change and pins what must stay.
- [ ] Given the REST adapter, when a scope is written with the range `192.0.2.0/24` and the
      exclusion `::ffff:0:0/96`, then the answer is 200 and the listing names the exclusion
      `0.0.0.0-255.255.255.255`. A test of `rest.rs` decides it. It passes before the change and
      pins what must stay.
- [ ] Given the existing test `a_scope_written_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses`
      of `rest.rs` and `a_recorded_scope_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses` of
      `crates/adapter-sqlite/tests/sqlite.rs`, when the suite runs, then both pass unchanged.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- crates/adapter-sqlite/
      docs/adr/ docs/SPECIFICATION.md` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/core-model/src/scope.rs`, `crates/adapter-rest/src/json.rs`,
  `crates/app/tests/rest.rs`, `docs/ARCHITECTURE.md` (the entry of `core-model`).
- `docs/adr/API-devices-merge-by-identifier-strength.md`, clause 21: `core-model` reads an
  address in its canonical form.
- `docs/adr/API-rest-on-axum-with-tokens.md`, clause 13: the limit of 65,536 addresses counts
  the addresses the allowed ranges hold, so a size that skips the block stays within it.
- `size` in `crates/core-app/src/core.rs`, which counts the limit from `AddressRange::size`, for
  the allowed ranges of a scope and for the start ranges of a run (`crates/core-app/src/run.rs`),
  and needs no change.
- `docs/CONVENTIONS.md`: "A name with a rule is a type that keeps it" and "A rule changes
  everywhere it is stated".
- The golden path: `a_range_in_ipv4_mapped_form_holds_its_ipv4_addresses` of `scope.rs`, and
  `a_scope_written_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses` of `rest.rs`.
- The seams: the unit tests of `scope.rs`, and the REST tests of `rest.rs`. The unit tests of
  `json.rs` may gain a case for the message.
- The new tests cite as the tests beside them:
  - in `rest.rs`, `// Verifies: API-rest-on-axum-with-tokens`, as
    `a_scope_written_in_ipv4_mapped_form_is_listed_by_its_ipv4_addresses` does;
  - in `scope.rs` and `json.rs`, no marker, as none of their tests has one.

  Citing an ADR changes no ADR. This ticket changes no ADR, proposed or accepted.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides each of criteria 1 to 9, a search criterion 10, and the checks criterion 11.
- The scope is one type of `core-model` and one parse of the REST adapter. A wrong result costs
  one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR and
  not the specification (DEV-agent-harness-of-three §1). It touches no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11):
  `crates/adapter-sqlite/`, which holds the tokens and the credentials, does not change. It counts
  as one ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a failing test of the ranges or the REST seam, or as an existing
  assertion that changes other than the one this ticket names, which the review reads against
  this ticket. The revert undoes it. The tests of criteria 1, 2, 3, and 5 prove it right, and
  they fail before the change. The tests of criteria 6, 7, and 8 pass before the change and pin
  what must stay, as criteria 4 and 9 do.
- Stop: the session writes what it found here and hands off where an existing assertion other
  than the one in `scope.rs` this ticket names would change, where `crates/adapter-sqlite/`, an
  ADR, proposed or accepted, or `docs/SPECIFICATION.md` would have to change, or where the checks
  stay red after three attempts.
