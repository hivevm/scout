# Ticket: An address with a zone counts without it

<!-- Cut from docs/plan/mapped-addresses/spec.md on 2026-12-26. Made from the backlog entry
     "A chassis ID with a zone that names no device joins two neighbours", under docs/backlog/ by
     the slug of that title, which the commit that files this ticket deletes. The maintainer
     answered Q6 (a) on 2026-12-26: `names_no_device` and `canonical` both drop the zone. -->

## What to build

A chassis ID or a management address that a neighbour announces with a zone, such as
`fe80::1%eth0`, counts as the address without its zone. A zone is local to the announcing device,
so it names nothing elsewhere.

- `identifier::names_no_device` and `identifier::canonical` in `crates/core-model/src/kinds.rs`
  both drop a zone, the `%` and what follows it, from a value whose part before the `%` is an IPv6
  address, before they read it. So the two read a zoned value alike, as they do today.
- A value whose part before the `%` is no IPv6 address stays as written by both, as today.
- So in `mod-topology`, a zoned link-local chassis ID or management address names no device, and
  two neighbours that announce one are two placeholders by their names. A zoned management address
  that names a device counts as that address in its canonical form.
- So in `mod-discovery`, a zoned link-local address of a report is no address of it, as today, and
  a zoned routable address is queried at the address without its zone, where an allowed range
  holds it.
- So a link set by hand whose end names the placeholder of an address with a zone, such as
  `address:2001:db8::10%eth0`, ends at the device that holds `2001:db8::10`, where none holds the
  address as written. `device_of` in `crates/mod-topology/src/by_hand.rs` calls `canonical` and
  needs no change. Today that end stays as named.
- `docs/ARCHITECTURE.md`, the entry of `core-model`, gets one sentence: its rule of what names no
  device and its canonical form read an IPv6 address without its zone.

A chassis ID keeps its value as announced where it names a device. This ticket changes no existing
assertion.

Out of scope: the SNMP adapter, which writes an address from an `IpAddr` and prints no zone. A
range of a scope, which the REST adapter parses without a zone, as today. The end a link set by
hand lists where no device holds it, which ticket 03 decides.

Out of scope as well: `identifier::left_out_of_own` in `kinds.rs`, the third reader of an address
there, which `mod-inventory` calls on a device's own addresses. It keeps reading a zoned
value such as `::1%lo` as no address. The SNMP adapter writes a device's own addresses from an
`IpAddr`, so none of them carries a zone.

## Acceptance criteria

- [ ] Given two reports from different reporters, of neighbours named `x` and `y`, that both
      announce the chassis ID `fe80::1%eth0` and no management address, when the topology is
      derived, then the placeholders are `name:x` and `name:y`, neither holds a chassis ID, and
      two links are listed. A test of `crates/mod-topology/tests/links.rs`, beside
      `two_neighbours_announcing_one_chassis_id_that_names_no_device_are_two_placeholders`,
      decides it.
- [ ] Given two reports of neighbours named `x` and `y` that both announce the management address
      `fe80::1%eth0` and no chassis ID, when the topology is derived, then the placeholders are
      `name:x` and `name:y`. A test of `links.rs`, beside
      `two_neighbours_announcing_one_management_address_that_names_no_device_are_two_placeholders`,
      decides it.
- [ ] Given a device asked at `2001:db8::10` and a report of a neighbour that announces only the
      management address `2001:db8::10%eth0`, when the topology is derived, then the link ends at
      that device and no placeholder is listed. A test of `links.rs`, beside
      `a_neighbour_announcing_an_ipv4_mapped_address_finds_its_device_at_the_ipv4_address`,
      decides it.
- [ ] Given a link set by hand from A `ge1` to the placeholder `address:2001:db8::10%eth0` and a
      device asked at `2001:db8::10`, when the topology is derived, then the link ends at that
      device. A test of `links.rs`, beside
      `a_placeholder_end_at_an_ipv4_mapped_address_goes_to_the_device_at_the_ipv4_address`,
      decides it.
- [ ] Given the allowed range `2001:db8::1-2001:db8::30` and the starting address `2001:db8::1`,
      when that target reports a neighbour announcing `2001:db8::10%eth0` and the run is planned
      again, then its one job goes to `2001:db8::10`. A test of
      `crates/mod-discovery/tests/targets.rs` decides it.
- [ ] Given the allowed range `192.0.2.1-192.0.2.9`, when the target `192.0.2.1` reports a
      neighbour announcing only `fe80::1%eth0`, then no job follows and the neighbour is named as
      not queried with the reason `NoAddress`. A test of `targets.rs`, beside
      `a_neighbour_announcing_only_a_link_local_address_has_no_address`, decides it. It passes
      before the change and pins what must stay.
- [ ] Given the existing tests of `links.rs` and `targets.rs`, when the suite runs, then each
      passes unchanged.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- crates/adapter-sqlite/
      crates/adapter-snmp/ docs/adr/ docs/SPECIFICATION.md` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/core-model/src/kinds.rs`, `crates/mod-topology/tests/links.rs`,
  `crates/mod-discovery/tests/targets.rs`, `docs/ARCHITECTURE.md` (the entry of `core-model`).
- `docs/adr/API-devices-merge-by-identifier-strength.md`, clause 21: `core-model` decides in one
  place what names no device, reads an address in its canonical form, and a link-local address
  names no device.
- `docs/adr/ARC-hand-set-links-are-corrections.md`, clause 4: a placeholder end ends at the
  device that holds the identifier the placeholder's identifier names.
- `neighbour_ids` in `crates/mod-topology/src/lib.rs` and `reports` in
  `crates/mod-discovery/src/lib.rs`, which call both functions, and `device_of` in
  `crates/mod-topology/src/by_hand.rs`, which calls `canonical`. None of them needs a change.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated".
- The golden path, two tests:
  - `two_neighbours_announcing_one_chassis_id_that_names_no_device_are_two_placeholders` of
    `links.rs`;
  - `a_neighbour_announcing_only_a_link_local_address_has_no_address` of `targets.rs`.
- The seams: the topology's `Deriver` through `links.rs`, and the planner of a run through
  `targets.rs`. `kinds.rs` has no unit tests and needs none.
- The new tests cite as the tests beside them:
  - in `links.rs`, `// Verifies: API-devices-merge-by-identifier-strength G-8 Q-3` for criteria 1
    and 2, and `// Verifies: API-devices-merge-by-identifier-strength G-8` for criterion 3;
  - in `links.rs`, `// Verifies: ARC-hand-set-links-are-corrections G-8` for criterion 4, as
    `a_placeholder_end_at_an_ipv4_mapped_address_goes_to_the_device_at_the_ipv4_address` does;
  - in `targets.rs`, `// Verifies: API-devices-merge-by-identifier-strength G-2 Q-2` for
    criterion 5, and `// Verifies: API-devices-merge-by-identifier-strength G-2` for criterion 6.

  Citing an ADR changes no ADR. This ticket changes no ADR, proposed or accepted.

## Blocked by

- docs/plan/mapped-addresses/01-a-range-that-touches-the-mapped-block-says-what-it-holds.md

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides each of criteria 1 to 7, a search criterion 8, and the checks criterion 9.
- The scope is two functions of `core-model`, which read a zone alike. A wrong result costs one
  revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR and
  not the specification (DEV-agent-harness-of-three §1). It moves a placeholder end of a link set
  by hand to the device of its address without the zone, under
  ARC-hand-set-links-are-corrections §4. The maintainer confirmed that reading on 2026-12-26:
  "as named" in that clause means the named identifier, read in its canonical form, as ticket 07
  of the revision of 2026-12-25 took it. It touches no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9). It starts only once ticket 01
  has closed, since both touch `crates/core-model/` and the entry of `core-model` in
  `docs/ARCHITECTURE.md`, so the two unattended tickets never run at once.
- A wrong result shows as a failing test of the links or the targets, or as an existing assertion
  that changes, which this ticket allows none of. The revert undoes it. The tests of criteria 1 to
  5 prove it right, and they fail before the change.
- Stop: the session writes what it found here and hands off where any existing assertion would
  change, where an ADR, proposed or accepted, or `docs/SPECIFICATION.md` would have to change,
  where a path outside `crates/core-model/src/kinds.rs`, the two test files, and
  `docs/ARCHITECTURE.md` would have to change, or where the checks stay red after three attempts.
