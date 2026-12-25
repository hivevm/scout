# Ticket: An address that names no device identifies nothing

<!-- Filed from three backlog entries, which the commit that files this ticket deletes:
     an-unspecified-chassis-id-joins-the-neighbours-that-announce-it,
     a-link-local-or-mapped-unspecified-address-still-joins-neighbours, and
     an-address-stored-before-the-adapter-left-it-out-is-still-listed. Their text stays in the
     history of docs/backlog/. The questions before the spec, answered by the maintainer on
     2026-12-25, are cited by number; the questions of the plan's review, answered the same day,
     as "of the review". -->

## What to build

An address that names no single device identifies nothing, wherever a domain module reads it, in
the observations stored before as in new ones:

- two neighbours that announce the same unspecified, IPv4-mapped unspecified, or link-local
  address, as a management address or as a chassis ID, stay two ends and two placeholders;
- a neighbour with an unspecified chassis ID finds its device by its management address;
- two reports of a run that share only such an address count as two devices, so each is queried;
- a neighbour that announces an IPv4-mapped address finds its device at the IPv4 address;
- a device lists no unspecified or loopback address among its own, its IPv4-mapped forms
  included; it keeps a link-local address it lists, and every address it was asked at
  (question 5 of the review).

`core-model` decides both in one place (questions 3 and 6), as the spec's *Implementation
decisions* state it. `mod-topology`, `mod-discovery`, and `mod-inventory` apply it
where they read (question 4). The adapter's filters stay, and no stored observation is rewritten.
A neighbour left with no identifier gives no link and no placeholder (question 5). The doc of a
device's addresses in `core-model` takes the rule; the comment in the schema `topology.neighbor/1`
and the docs of the adapter's filters stay, as the spec says.

The test `an_address_a_device_lists_recognizes_no_device` lists a loopback address today; the
session changes that address to one of a documentation range, and nothing else of the test.

The rule goes into the proposed ADR API-devices-merge-by-identifier-strength as a clause of its
own, beside clause 2 on a virtual MAC address (question 11). The session appends it as a new
clause, so that no clause number the tests or the docs cite moves. It words the clause as the
spec's *What names no device* states the rule: the stricter rule for a neighbour's identifiers
and a report's addresses, and for a device's own list the unspecified and loopback addresses
alone. The session adds to *Applies to* the functions of `crates/core-model/` that decide what
names no device and what a device's own list leaves out, and their readers in
`crates/mod-topology/` and `crates/mod-discovery/`. The clause names the three readers. The
session commits the clause first, in a commit that changes nothing outside `docs/adr/`, and stops
for the maintainer's review of it (see *Mode*). After the implementation, it names the tests of
this ticket under *Enforcement* in a second commit of ADRs only, and corrects the sentence of
*Enforcement* that names `identity.rs` alone.

## Acceptance criteria

- [ ] Given two reporters, each with a neighbour of another name whose chassis ID is `0.0.0.0`,
      and the same again with `::`, with `::ffff:0.0.0.0`, and with `fe80::1`, when the topology
      derives, then it lists no placeholder of that chassis ID, and the two neighbours are two
      placeholders.
- [ ] Given two reporters, each with a neighbour of another name that announces the same
      management address, once `fe80::1`, once `169.254.0.1`, and once `::ffff:0.0.0.0`, when the
      topology derives, then it lists no placeholder of that address, and the two neighbours are
      two placeholders.
- [ ] Given a device that holds a chassis ID and the address `192.0.2.10`, and a report of a
      neighbour with the chassis ID `0.0.0.0` and the management address `192.0.2.10`, when the
      topology derives, then the link ends at that device, not at a placeholder.
- [ ] Given a device at `192.0.2.10`, and a report of a neighbour that announces
      `::ffff:192.0.2.10` alone, when the topology derives, then the link ends at that device.
- [ ] Given a report of a neighbour whose only identifier is the chassis ID `0.0.0.0`, or the
      management address `fe80::1`, when the topology derives, then it gives no link and no
      placeholder for it.
- [ ] Given a neighbour that announces a loopback management address, when the topology derives,
      then that address still finds its device; a new test of the links pins it.
- [ ] Given a run whose reports name two neighbours with distinct addresses in the allowed ranges
      that share `fe80::1`, one of them in an exclusion, when the run plans, then the other one
      gets its job.
- [ ] Given a run whose one report names a neighbour that announces `::ffff:192.0.2.20`
      alone, with `192.0.2.20` in an allowed range, when the run plans, then it gives a job
      at `192.0.2.20` and none at the mapped form; given a second neighbour that announces
      `192.0.2.20`, then the address still gets one job; and given `192.0.2.20` in an
      exclusion, then the neighbour gets no job, with the reason excluded.
- [ ] Given a run whose one report names a neighbour that announces `fe80::1` alone, when the run
      plans, then the neighbour gets no job, with the reason no address.
- [ ] Given a device asked at an address on `127.0.0.0/8` whose observations list `0.0.0.0`,
      `::ffff:0.0.0.0`, `127.0.0.2`, `::ffff:127.0.0.2`, `169.254.0.1`, `fe80::1`, and
      `::ffff:192.0.2.11`, when the inventory derives, then the device lists none of the first
      four, lists the last three as they are listed, and still lists the address it was asked at.
- [ ] Given the recording by SNMPv2c, when its R1 test derives it, then the device lists no
      `0.0.0.0`, and `git diff --stat origin/main...HEAD -- crates/simulator/recorded/` shows
      nothing.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- crates/adapter-sqlite/` runs,
      then it shows nothing: no migration rewrites a stored observation.
- [ ] Given the change, when `git grep -n -i "names no device"
      docs/adr/API-devices-merge-by-identifier-strength.md` runs, then it finds the new clause in
      the *Decision*; and `git grep -c "Verifies:.*API-devices-merge-by-identifier-strength"
      crates/mod-topology/tests/links.rs crates/mod-discovery/tests/targets.rs` counts at least
      one in each, and each test so marked stands by name under the new clause.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `crates/core-model/src/` (beside `strength` in `kinds.rs`, and the doc of
  `Device::addresses` in `device.rs`),
  `crates/mod-topology/src/lib.rs` (`neighbour_ids`, `Built::add`, `placeholder`),
  `crates/mod-topology/tests/links.rs`, `crates/mod-discovery/src/lib.rs` (`reports`, `Devices`),
  `crates/mod-discovery/tests/targets.rs`,
  `crates/mod-inventory/src/output.rs` (where `addresses` is built),
  `crates/mod-inventory/tests/identity.rs` (the R1 tests of the recordings, and
  `an_address_a_device_lists_recognizes_no_device`),
  `docs/adr/API-devices-merge-by-identifier-strength.md`, `docs/ARCHITECTURE.md` (the entries of
  the three domain modules).
- The spec `docs/plan/neighbour-reports/spec.md`, its *Existing behaviour* and *Implementation
  decisions*.
- The filters it keeps: `of_neighbour` in `crates/adapter-snmp/src/neighbours.rs`, `of_device` in
  `crates/adapter-snmp/src/read.rs`, and the comment on `management_addresses` in the schema
  `topology.neighbor/1`.
- The lookup of a report's device in `crates/core-model/src/device.rs`.
- Glossary: identifier, placeholder, observation, evidence, run, scope.
- `docs/CONVENTIONS.md`: "A rule about a device holds for the device, not for one report of it",
  "A rule changes everywhere it is stated", "A test builds its payloads from the generated types".
- The golden path: `a_virtual_router_mac_as_a_chassis_id_merges_no_two_devices` in
  `crates/mod-inventory/tests/identity.rs`, the rule of clause 2 that this clause stands beside.

## Blocked by

- None (can start immediately)

## Mode

with the human: the clause in API-devices-merge-by-identifier-strength is the maintainer's
to decide (DEV-agent-harness-of-three §1). The session must first add the clause to the
*Decision* in a commit that changes nothing outside `docs/adr/`, and stop for the
maintainer's review of it (NUC-decisions-are-proposed-then-accepted §3). After the review it
may implement and test alone. It names the tests under *Enforcement* in a second commit of
ADRs only (NUC-decisions-are-proposed-then-accepted §4). The hand-off names the commit the
maintainer reviewed. The conditions of
NUC-large-work-is-planned §10 and DEV-agent-harness-of-three §11, each answered:

- A test or a search decides each criterion: tests of the three domain modules decide criteria 1
  to 11, a search the second half of criterion 11 and criteria 12 and 13, and the checks
  criterion 14.
- The scope is that place in `core-model`, its three readers, and one clause of a proposed ADR;
  no schema, store, or adapter changes, and a wrong result costs one revert.
- It touches the one thing the harness keeps with the human, an ADR, and stops for it as above.
  It stores, encrypts, decrypts, assigns, and hands out no credential, so
  DEV-agent-harness-of-three §11 does not keep it with the human. It counts as one ticket under
  the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a link, a placeholder, or a job lost or joined that the existing tests
  of the links, the targets, and the identity catch, or as a loopback neighbour of the simulator
  that no longer finds its device, which criterion 6 and the end-to-end tests of `app` catch. It
  is undone by reverting the merge.
- Stop: the session writes what it found here and hands off in any of these cases:
  - the maintainer has not reviewed the clause's commit;
  - a criterion needs a stored observation rewritten, or the adapter's filters changed;
  - an existing test of the links, the targets, or the identity has to change its expectation
    beyond `an_address_a_device_lists_recognizes_no_device` and the changes the spec's *Existing
    behaviour* names;
  - the clause cannot be worded so that clauses 1 to 20 keep their numbers;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
