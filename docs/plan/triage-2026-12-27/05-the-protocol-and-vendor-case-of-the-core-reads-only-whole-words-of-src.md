# Ticket: The protocol and vendor case of the core reads only whole words of `src/`

<!-- Filed on 2026-12-27 from the backlog entry
     the-protocol-and-vendor-case-of-the-core-reads-only-whole-words-of-src, by the maintainer's
     triage of that day, without a spec. The review of ticket 02 of the revision of 2026-12-25
     found four gaps. The maintainer dropped the entry's `Drafted:` line at that triage: no draft
     exists, and the entry is the project's own. This ticket takes the three gaps of the test. The
     fourth, on the Enforcement of ARC-ports-and-adapters, stays in the backlog entry for the next
     normalization, the maintainer's. -->

## What to build

The case `the_core_names_no_protocol_or_vendor` of the architecture test cites Q-4 for "no
protocol or vendor name appears in the code of the core". It decides that sentence only in part.
None of its gaps hides a use in the core today. The session closes three:

- **Names glued to letters or digits.** `words` splits a line at every character that is not
  alphanumeric, so `lldp_port` is found. A name with a letter or a digit beside it is one word and
  is not found: `LldpReport`, `SnmpTarget`, `snmpv3`, `SNMPv2c`, `lldpd`. Type names in Rust are
  CamelCase, and the usual spelling of the versions is `SNMPv3`, so these are the likeliest forms
  of a real use. The case finds them, for example by splitting a word at case changes and at a
  digit, and by matching the names of four letters and more as a substring.
- **The generated types and `build.rs` are not read.** The case reads the `src/` files of the core
  crates. `core-model` generates types from `schema/` by `crates/core-model/build.rs`, and those
  types are code of the core too. The case reads `crates/core-model/build.rs`, as the async case
  does, and the `.proto` files of `schema/` outside their comments.
- **The vendor list is a copy.** The 16 vendor names of `ADAPTER_NAMES` equal `VENDORS` of
  `crates/adapter-snmp/src/vendors.rs` in order today, as literals of the case's own. A case reads
  `vendors.rs` and fails on a vendor name of `VENDORS` that `ADAPTER_NAMES` lacks, so a vendor
  added later is held to the rule too.

The core itself does not change.

## Acceptance criteria

- [ ] Given the lines `struct LldpReport;`, `fn snmp_target() -> SnmpTarget`, `let v = snmpv3;`,
  `const V: &str = SNMPv2c;`, and `use lldpd;` outside comments, when `name_violations` reads
  them, then it names each, and it still names `lldp_port` and `D-Link`.
- [ ] Given a `.proto` source with a field `string lldp_port = 1;`, when the case reads it, then it
  names the field; and given the name only in a `//` comment of the source, then it names nothing.
- [ ] Given the tree, when `the_core_names_no_protocol_or_vendor` runs, then it reads
  `crates/core-model/build.rs` and each `.proto` file under `schema/`, asserts that it read at
  least one of each, and passes.
- [ ] Given a copy of the source of `VENDORS` with one vendor name added that `ADAPTER_NAMES`
  lacks, when the vendor case reads it, then it fails and names that vendor; and given
  `crates/adapter-snmp/src/vendors.rs` as it is, then it passes.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/app/tests/architecture.rs` and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/app/tests/architecture.rs` (`the_core_names_no_protocol_or_vendor`,
  `ADAPTER_NAMES`, `words`, and `name_violations`).
- Read only: `crates/core-model/build.rs`, `schema/`, and `VENDORS` in
  `crates/adapter-snmp/src/vendors.rs`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  ARC-ports-and-adapters names `crates/` and the architecture test; ARC-protobuf-schemas names
  `schema/`; API-snmp-through-proto-snmp names `crates/adapter-snmp/` and the architecture test.
- `docs/SPECIFICATION.md`, Q-4, read only: the sentence the case cites.
- The golden path: `the_core_holds_no_async_code` in the same file, which reads `build.rs`
  beside `src/`; and the split into word parts of `scripts/check-avoided-terms.sh`, at `_`, at a
  case change, and between letters and digits.
- The seam: the architecture test, its unit cases on `name_violations` and on a source text.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The tests decide criteria 1 to 4: the new cases of the architecture test on source texts, and
  the case on the tree. `git diff --stat` decides criterion 5, and the gate criterion 6.
- The scope is one test file. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red architecture test, a form of the five that is not found, or a
  line outside the test file. The revert undoes it. The cases on the five forms, on a schema
  field, and on an added vendor prove it right.
- Stop: the session writes what it found here and hands off where the stricter case finds a name
  in the code of the core or in `schema/`, a real use or a word that only holds the letters,
  since the core and the schemas do not change here; where the *Enforcement* of
  ARC-ports-and-adapters or another clause of an ADR would have to change; or where the checks
  stay red after three attempts.
