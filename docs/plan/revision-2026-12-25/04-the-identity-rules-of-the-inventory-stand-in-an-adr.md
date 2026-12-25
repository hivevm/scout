# Ticket: The identity rules of the inventory stand in a proposed ADR

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery, as a
     proposed ADR, which needs no evidence (NUC-design-is-revised §3). The finding: the rules by
     which `mod-inventory` merges observations into devices and keeps a device's identifier stand
     in the section *Device identity* of the spec, decided by the maintainer on 2026-12-22. The
     revision deletes the spec. The ADR of derivers that read their earlier results, which
     API-derive-per-wave superseded, left these rules out of its scope, "which the feature spec
     and its ticket decide", and API-derive-per-wave does not state them either. G-5 states only
     their core. After the deletion,
     `docs/ARCHITECTURE.md` describes them and no decision in force holds them, while a device's
     identifier is what every client of the API and every correction by hand names. -->

## What to build

A `proposed` ADR, written through the skill `propose-adr`, that records the identity rules of the
inventory as the spec decided them and the tests hold them today:

- strong, medium, and weak identifiers, and when each merges two devices;
- the recognition of a device without other identifiers by its address, scope, and sysObjectID;
- virtual MAC addresses, which count as no identifier;
- the identifier a device gets when it is first seen, and when it keeps it: a stronger
  identifier, a unit, or an address gained;
- the merge, which keeps the identifier of the device seen first and makes the other an alias
  with its evidence, and the query by an alias;
- the split, which keeps the identifier on the side seen first and hands each alias back;
- a correction by hand, which names identifiers or devices, and wins;
- what stays undecided: the sighting at a new address of two devices with the same fixed
  identifiers (the backlog entry `same-serial-move-is-undecided.md`).

The ADR decides nothing new. The revision of 2026-12-25 found two differences already, which
the overview words as the code does:

- the spec recognizes a device without other identifiers by the same address, scope, and
  sysObjectID; the code takes the device that holds the address now where the sysObjectIDs
  agree or one is unknown, and failing that the device founded last of those known by weak
  identifiers alone that were asked at the address;
- the spec takes a new identifier from the observations that founded the device; the code takes
  it from the scope and the best strong or medium identifier of the device, or, known by weak
  identifiers alone, from the first address it was asked at, or else the first identifier of its
  subject, and its sysObjectID where known.

Three doc comments state these rules in an older form:

- the doc comment of `anchor` (`crates/mod-inventory/src/output.rs:40-41`) and that of
  `DeviceId` (`crates/core-model/src/device.rs:12-14`) name the first address and the object
  identifier, without the first identifier of the subject for a device asked at no address, and
  without "where known";
- the module comment of `crates/mod-inventory/src/identity.rs:5-6` recognizes a sighting as the
  holder of its address "if their object identifiers agree", without "or one is unknown".

The session corrects the three comments to the wording of the overview.

Where the code and the spec disagree, the session names the difference in the ADR's *Context*
and in its hand-off, and the maintainer decides it; it changes no behaviour of the code. Its
*Enforcement* names the tests of `crates/mod-inventory/tests/identity.rs` that hold each rule, by
name.

The maintainer reviews the ADR and flips its status; the session does not.

## Acceptance criteria

- [ ] Given the branch, when `docs/adr/` is read, then one new ADR with the status proposed
      states each rule of the list above, and its *Context* cites the section *Device identity*
      of `docs/plan/snmp-discovery/spec.md` at 5fcdd0d.
- [ ] Given the ADR, when its *Enforcement* is read, then each rule names at least one test of
      `crates/mod-inventory/tests/identity.rs` by name, and each test it names exists.
- [ ] Given the ADR, when `scripts/sensor-plain-rules.sh --require` and
      `scripts/check-docs.sh` run, then they pass.
- [ ] Given the change, when `docs/ARCHITECTURE.md` is read, then the entry of `mod-inventory`
      links the ADR where it states the identity rules.
- [ ] Given the change, when the doc comments of `anchor` and `DeviceId` and the module
      comment of `crates/mod-inventory/src/identity.rs` are read, then each states its rule as
      the overview does, and `git diff origin/main -- crates/` changes no line outside a comment.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `docs/adr/` (one new file and the index), `docs/ARCHITECTURE.md` (the entry of
  `mod-inventory`), the three doc comments in `crates/mod-inventory/src/output.rs`,
  `crates/mod-inventory/src/identity.rs`, and `crates/core-model/src/device.rs`.
- The skill `propose-adr`; `docs/adr/README.md`, its mechanics; NUC-adrs-are-named-by-category.
- `git show 5fcdd0d:docs/plan/snmp-discovery/spec.md`, the section *Device identity* and the
  goal G-5.
- `docs/adr/ARC-derivers-read-their-earlier-results.md`, superseded by API-derive-per-wave,
  its *Out of scope*; API-derive-per-wave; ARC-hand-set-links-are-corrections, its clauses on
  aliases.
- `crates/mod-inventory/src/identity.rs` and `crates/mod-inventory/tests/identity.rs`.
- The backlog entries `same-serial-move-is-undecided.md` and
  `undoing-a-merge-takes-two-corrections.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is the human's to accept
(NUC-decisions-are-proposed-then-accepted §5), and a difference between the code and the spec
that the session finds is the maintainer's to decide. The session may draft the ADR alone and
must stop at the proposal.
