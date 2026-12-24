# Ticket: The enterprise number of a sysObjectID is parsed once

<!-- Filed by the design revision of 2026-12-24, by the maintainer's instruction of 2026-12-24
     (question 8 (a) of the revision of 2026-12-24), without evidence of a failure: no review
     finding, red commit, rework, or measure shows the two parses disagreeing on a real answer.
     NUC-design-is-revised §3 keeps such a candidate out of tickets; the maintainer filed it as a
     latent bug all the same. The finding: `enterprise` in `crates/adapter-snmp/src/vendors.rs`
     and `enterprise` in `crates/mod-inventory/src/sighting.rs` each parse the number after
     `1.3.6.1.4.1.`, by different rules. -->

## What to build

The adapter names a vendor by the enterprise number of a device's `sysObjectID`, and the
inventory keeps the number where no vendor is named and prefixes a chassis serial with it. Both
must read the same number from the same identifier. Today they parse it by two rules:

- the adapter strips `1.3.6.1.4.1.` and parses the next arc as a `u32`;
- the inventory first trims every leading dot, then takes the next arc as text when it is
  nonempty and all ASCII digits.

On made-up identifiers they disagree on these forms, read on 2026-12-24 by running both bodies:

| Form | Example | Adapter | Inventory |
|------|---------|---------|-----------|
| One leading dot | `.1.3.6.1.4.1.890.1` | none | `890` |
| Several leading dots | `..1.3.6.1.4.1.890` | none | `890` |
| A plus sign | `1.3.6.1.4.1.+890.1` | 890 | none |
| Leading zeros | `1.3.6.1.4.1.0890.1` | 890 | `0890` |
| Beyond 2^32 − 1 | `1.3.6.1.4.1.4294967296.1` | none | `4294967296` |

They agree on the plain form, on an empty arc, on an arc that is not digits, and on an
identifier outside the enterprises.

One parse replaces both, in `core-model`, the one crate both depend on, and returns the number.
It reads each form so:

- one leading dot is the textual form of tools such as Net-SNMP, and it is read as without it;
- several leading dots name no number;
- a sign names no number;
- leading zeros are read as the number, so `0890` is 890;
- an arc beyond 2^32 − 1 names no number, since a sub-identifier is at most 2^32 − 1
  (RFC 2578, section 3.5; the session reads the RFC and cites it with the date it read it).

The inventory writes the number in decimal where it writes it today.

## Acceptance criteria

- [ ] Given the tree after the change, when `crates/*/src` is searched for the functions named
      `enterprise` and for the prefix `1.3.6.1.4.1.` outside comments, then the one parse of
      `core-model` and its constant hold the prefix, no function of `adapter-snmp` or
      `mod-inventory` parses the number, and each caller of a parse today calls the one parse:
      the two in `vendors.rs`, the one in `sighting.rs`, and the one in
      `crates/mod-inventory/src/output.rs` (counted on 2026-12-24). Today the prefix stands as a
      constant in `vendors.rs` and in `sighting.rs`, each beside its own parse; a comment of
      `mib.rs` names an OID under it and is no parse.
- [ ] Given each form of the table, when the one parse reads it, then it returns the number or
      none as the list above says; one test case stands for each form.
- [ ] Given a device whose `sysObjectID` has one leading dot and the number of a known vendor,
      when the adapter reads it, then it names the vendor, and the inventory keeps the same
      number the adapter read.
- [ ] Given an identifier with leading zeros in its enterprise arc and no vendor named, when the
      inventory builds the device, then its vendor is the number without the zeros, and the
      prefix of its chassis serial is the same.
- [ ] Given the plain form, when the tests of `adapter-snmp` and `mod-inventory` run, then they
      pass unchanged, the recorded cases included.

## Read first

- Touches: `crates/core-model/src/` (a new function and its tests),
  `crates/adapter-snmp/src/vendors.rs`, `crates/mod-inventory/src/sighting.rs`,
  `crates/mod-inventory/src/output.rs` (its caller of `enterprise`)
- ARC-ports-and-adapters (what `core-model` may hold), API-lists-in-force-by-order,
  API-snmp-through-proto-snmp.
- The test of the vendor names:
  `a_known_enterprise_number_names_its_vendor_and_a_zyxel_names_its_model_in_its_description` in
  `crates/adapter-snmp/tests/inventory.rs`.
- The examples of the table are made up. The session uses no identifier of a real device in a
  test or a commit.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- Each criterion is decided by a test, as listed, or by the search of criterion 1.
- The scope is one function of `core-model` and its two callers; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work: the parse
  stores, encrypts, and hands out no credential. It counts as one ticket under the cap of three.
- A wrong result shows as a vendor or a serial prefix that changes in a recorded case, or as a
  surviving mutant of the mutants sensor; the revert undoes it. The cases of criteria 2 to 4, each
  seen to fail against one of the two parses of today, prove it right.
- Stop: the session writes what it found here and hands off in any of these cases:
  - an ADR keeps the parse out of `core-model`, and no other crate both depend on fits;
  - a recorded case would have to change;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
