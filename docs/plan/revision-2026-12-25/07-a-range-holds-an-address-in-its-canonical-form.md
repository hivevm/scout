# Ticket: A range holds an address in its canonical form

<!-- Filed by the second design revision of 2026-12-25, the revision of the spec
     neighbour-reports. Made from the backlog entry
     `docs/backlog/a-range-written-in-ipv4-mapped-form-holds-no-ipv4-address.md`, which the commit
     that files this ticket deletes. Evidence: finding 1 of review round 1 of ticket 01 of
     neighbour-reports, a must-fix, and its lesser findings 5 and 10. Since that ticket,
     mod-discovery and mod-topology read an announced address in its canonical form, and the
     ranges, the exclusions, and a hand-set end compare it as written. That is a rule each caller
     has to remember, which the convention "A name with a rule is a type that keeps it" answers.
     The entry left open whether `AddressRange` refuses a mapped form or stores it in canonical
     form. The revision decided by recommendation that it stores it in canonical form, because the
     REST adapter accepts the mapped form today and no client then breaks. The maintainer may
     overturn that; the hand-off of the revision names the choice. The ticket runs unattended on
     clause 21 of the proposed API-devices-merge-by-identifier-strength, which the maintainer has
     not reviewed. -->

## What to build

An address in IPv4-mapped form, such as `::ffff:192.0.2.20`, must mean its IPv4 address in the
ranges of a scope, in the targets of a run, and at a hand-set end that names a device by its
address. The class was looked for in `mod-discovery` and `mod-topology`, not in `core-app`, the
collector, or the adapters.

- `AddressRange::new` in `crates/core-model/src/scope.rs` stores each end in its canonical form.
  A range whose ends differ in family after that is refused, as a range of two families is today.
  `AddressRange::contains` reads the address it is given in its canonical form. So a range, an
  exclusion, or a starting range written in mapped form holds the IPv4 addresses, through the
  REST adapter and through a scope stored before the change. `crates/adapter-sqlite/src/` does
  not change: `StoredRange::into_range` builds its ranges through `AddressRange::new`.
- `mod-discovery` then plans no job at an address that an exclusion in mapped form names, and
  queries a device asked at a mapped address no second time at its IPv4 address. Each job of a
  starting range in mapped form goes to the IPv4 address.
- `device_of` in `crates/mod-topology/src/by_hand.rs` looks the value of a placeholder of
  the kind `address` up as written, and where that lookup names no device, in its
  canonical form. So a link set by hand whose end names `address:::ffff:192.0.2.10` ends at
  the device at `192.0.2.10`, and still ends at a device that holds
  `address:::ffff:192.0.2.10`. Where no device holds either, the end stays as named
  (ARC-hand-set-links-are-corrections §4).

The existing assertion `assert!(!range.contains(ip("::ffff:192.0.2.11")))` of
`a_range_holds_its_ends_and_what_lies_between` in `scope.rs` pins the old rule. It becomes an
assertion that the range holds that address. It is the one existing assertion this ticket
changes.

Out of scope: a device founded at a mapped address before the change keeps its identifier
`address:::ffff:…` (clause 14 of API-devices-merge-by-identifier-strength). No stored observation
is rewritten. A hand-set end `address:::ffff:…` that no device holds does not join the derived
placeholder `address:…` of the same address. A chassis ID with a zone, such as `fe80::1%eth0`, is
read as today. The backlog holds each of these three cases.

## Acceptance criteria

- [ ] Given the range `::ffff:192.0.2.10-::ffff:192.0.2.12`, when it is built, then its first
      and last addresses are `192.0.2.10` and `192.0.2.12`, and it holds `192.0.2.11` and
      `::ffff:192.0.2.11`.
- [ ] Given the range `::fffe:ffff:ffff-::ffff:0.0.0.5`, when it is built, then it is refused.
- [ ] Given the allowed range `192.0.2.1-192.0.2.30`, the exclusion `::ffff:192.0.2.20`, and a
      target that reports a neighbour announcing `::ffff:192.0.2.20`, when the run is planned,
      then no job goes to `192.0.2.20`, and the neighbour is named as not queried with the reason
      `Excluded`. A test of `crates/mod-discovery/tests/targets.rs` decides it.
- [ ] Given the allowed ranges `192.0.2.1-192.0.2.30` and
      `::ffff:192.0.2.1-::ffff:192.0.2.30` and the starting range `::ffff:192.0.2.2`, when the
      run is planned, then its one job goes to `192.0.2.2`. Given that this target then reports a
      neighbour announcing `::ffff:192.0.2.2`, when the run is planned again, then no job
      follows. A test of `targets.rs` decides it.
- [ ] Given a link set by hand whose end names the placeholder `address:::ffff:192.0.2.10`, and
      a device asked at `192.0.2.10`, when the topology is derived, then the end is at that
      device. A test of `crates/mod-topology/tests/` decides it.
- [ ] Given a link set by hand whose end names the placeholder
      `address:::ffff:192.0.2.10`, and a device that holds the identifier
      `address:::ffff:192.0.2.10`, when the topology is derived, then the end is at that
      device. A test of `crates/mod-topology/tests/links.rs` decides it. It passes before
      the change and pins what must stay.
- [ ] Given the REST adapter, when a scope is written with the range `::ffff:192.0.2.0/120`,
      then the listing of the scopes names the range `192.0.2.0-192.0.2.255`. A test of
      `crates/app/tests/rest.rs`, beside `a_scope_is_defined_listed_and_refused_over_the_limit`,
      decides it.
- [ ] Given a scope body recorded at the base before `AddressRange` changes, with the range
      `::ffff:192.0.2.10-::ffff:192.0.2.12` and the exclusion `::ffff:192.0.2.11`, written into
      the table `scopes`, when the scopes are listed, then the range is `192.0.2.10` to
      `192.0.2.12` and the exclusion `192.0.2.11`. A test of
      `crates/adapter-sqlite/tests/sqlite.rs` decides it, with the body as a file under
      `crates/adapter-sqlite/tests/recorded/`, as the recorded device bodies there. The session
      records the body before it changes `scope.rs`. The file's comment names the commit it was
      recorded at, and its two ranges read `::ffff:192.0.2.10` to `::ffff:192.0.2.12` and
      `::ffff:192.0.2.11` in the bytes.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- crates/adapter-sqlite/src/
      crates/simulator/recorded/` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/core-model/src/scope.rs`, `crates/mod-discovery/tests/targets.rs`,
  `crates/mod-topology/src/by_hand.rs`, `crates/mod-topology/tests/`,
  `crates/app/tests/rest.rs`, `crates/adapter-sqlite/tests/`, `docs/ARCHITECTURE.md` (the
  entries of `core-model`, `mod-discovery`, and `mod-topology`).
- `docs/adr/API-devices-merge-by-identifier-strength.md`, clause 21;
  `docs/adr/ARC-hand-set-links-are-corrections.md`, clause 4 of the *Decision*.
- `parse_range` in `crates/adapter-rest/src/json.rs`, which builds a range through
  `AddressRange::new` and needs no change.
- `docs/CONVENTIONS.md`: "A name with a rule is a type that keeps it", "A rule changes everywhere
  it is stated", and "A rule about a device holds for the device, not for one report of it".
- The golden path, two tests:
  - `a_neighbour_announcing_an_ipv4_mapped_address_is_queried_at_the_ipv4_address` of
    `targets.rs`;
  - `a_neighbour_announcing_an_ipv4_mapped_address_finds_its_device_at_the_ipv4_address` of
    `links.rs`.
- The new tests cite as the tests beside them:
  - in `targets.rs`, `// Verifies: G-2 Q-2`, the criteria of its golden path without the
    proposed ADR;
  - in `links.rs`, `// Verifies: ARC-hand-set-links-are-corrections G-8`, as
    `a_placeholder_end_goes_to_the_device_that_later_holds_its_identifier` does;
  - in `rest.rs` and `sqlite.rs`, `// Verifies: API-rest-on-axum-with-tokens`, as
    `a_scope_is_defined_listed_and_refused_over_the_limit` does;
  - in `scope.rs`, no marker, as none of its tests has one.

  Citing an ADR changes no ADR. This ticket changes no ADR, proposed or accepted.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides each of criteria 1 to 8, the search criterion 9, and the checks criterion 10.
- The scope is one constructor, one comparison, and one lookup; a wrong result costs one revert.
- It touches no code that stores, encrypts, decrypts, assigns, or hands out credentials
  (DEV-agent-harness-of-three §11): `crates/adapter-sqlite/src/`, which holds the tokens, does
  not change. The test and the recorded body under `crates/adapter-sqlite/tests/` read a stored
  scope and no credential. It counts as one ticket under the cap of three.
- A wrong result shows as a failing test of the targets, the links, the REST seam, or the store, or
  as an existing expectation that changes, which the review reads against this ticket; the revert
  undoes it. One corner breaks by design: a scope stored before the change whose range runs from
  outside the mapped block into it or out of it, such as `::fffe:ffff:ffff-::ffff:0.0.0.5`, loads
  today and then fails to load. Only a range written as `first-last` reaches it. The listing of
  the scopes fails with a `StoreError` that names the range, and lists no other scope either
  (`StoredRange::into_range` and `scopes` in `crates/adapter-sqlite/src/settings.rs`); the revert
  undoes it too.
- Stop: the session writes what it found here and hands off where an existing assertion other
  than the one in `scope.rs` this ticket names would change, where `crates/adapter-sqlite/src/`
  or an ADR, proposed or accepted, would have to change, or where the checks stay red after three
  attempts.
