# Ticket: The SNMP adapter renders an identifier that is no text in one way

<!-- Filed by the design revision of 2026-12-23 (2). Logic written a second time, and a defect it
     left. Evidence: the review of ticket 09 of `snmp-discovery` (lossy binary identifiers,
     e5aab2c) and must-fix 3 of its second round (68569eb). -->

## What to build

`text` of `crates/adapter-snmp/src/read.rs` uses `from_utf8_lossy`; `text_or_hex` of
`neighbours.rs` renders octets that are no UTF-8 in hexadecimal; `hex`, `mac`, `mac_or_hex`, and
`network_address` render hexadecimal again. e5aab2c gave the LLDP chassis and port IDs
`text_or_hex`, so that two binary identifiers stay two. The CDP device ID and device port and the
LLDP system name still go through the lossy `row_text`. Two devices whose CDP device IDs differ
only in octets that are no UTF-8 would get one name.

One rendering of octets as text or hexadecimal serves each identifier the adapter sends.

## Acceptance criteria

- [ ] Given a CDP device ID of octets that are no UTF-8, when the adapter reads it, then it goes
      out in hexadecimal, as an LLDP chassis ID does.
- [ ] Given two such IDs that differ in one octet, when both are read, then they stay two.
- [ ] Given a CDP device port of octets that are no UTF-8, when the adapter reads it, then it goes
      out in hexadecimal.
- [ ] Given the adapter, when it renders octets, then one function decides text or hexadecimal.

## Read first

- Touches: `crates/adapter-snmp/src/read.rs`, `crates/adapter-snmp/src/neighbours.rs`,
  `crates/adapter-snmp/tests/neighbours.rs`
- ADRs: API-snmp-through-proto-snmp.
- Glossary: Identifier.

## Blocked by

- docs/plan/revision-2026-12-23b/05-snmp-closes-a-table-once.md (the same files)

## Mode

with the human: the adapter holds credentials in memory (DEV-agent-harness-of-three).
