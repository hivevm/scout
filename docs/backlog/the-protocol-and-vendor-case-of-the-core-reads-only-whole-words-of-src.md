# The protocol and vendor case of the core reads only whole words of `src/`

**Observed:** The case `the_core_names_no_protocol_or_vendor` cites Q-4 for "no protocol or
vendor name appears in the code of the core". It decides that sentence only in part. The review
of ticket 02 of the revision of 2026-12-25 found four gaps. None hides a use in the core today.

- **Names glued to letters or digits.** A word is split at every non-alphanumeric character,
  `_` included, so `lldp_port` is found. A name with a letter or a digit beside it is one word and
  is not found: `LldpReport`, `SnmpTarget`, `snmpv3`, `SNMPv2c`, `lldpd`. Type names in Rust are
  CamelCase and the usual spelling of the versions is `SNMPv3`, so these are the likeliest forms
  of a real use. A search by substring over the `src/` of the five core crates and
  `crates/core-model/build.rs` found no such use on 2026-12-25. A fix splits a word at case
  changes and at a digit, or matches the names of four letters and more by substring.
- **The generated types and `build.rs` are not read.** The case reads the `src/` files of the
  core. `core-model` generates types from `schema/` by `crates/core-model/build.rs`, and those
  types are code of the core too. A field or a value of a schema that names a protocol passes the
  case. Today `schema/` names protocols in one comment only, in
  `schema/scout/topology/neighbor/v1/neighbor.proto`. The case does not read `build.rs` either,
  though the async case does. A fix reads `build.rs` and the `.proto` files of `schema/` outside
  comments.
- **The vendor list is a copy.** The 16 vendor names of `ADAPTER_NAMES` equal `VENDORS` of
  `crates/adapter-snmp/src/vendors.rs` in order today. The ticket wanted literals of the case's
  own, so a vendor added to `VENDORS` later is not added to the case. A fix is a case that reads
  `vendors.rs` and fails on a name that `ADAPTER_NAMES` lacks.
- **The *Enforcement* of ARC-ports-and-adapters.** Its last point says that whether an
  identifier of the core names a protocol or a vendor is not mechanically decidable, so review
  decides it. The case now decides it for the names of its list. The sentence stays true for
  names off the list, but it no longer says what a check covers. The ADR is immutable, so a
  design revision decides whether a successor restates it.

**Where:** `the_core_names_no_protocol_or_vendor`, `ADAPTER_NAMES`, `words`, and
`name_violations` in `crates/app/tests/architecture.rs`; `crates/core-model/build.rs` and
`schema/`; `VENDORS` in `crates/adapter-snmp/src/vendors.rs`; the *Enforcement* of
`docs/adr/ARC-ports-and-adapters.md`.

Drafted: 2026-12-25
