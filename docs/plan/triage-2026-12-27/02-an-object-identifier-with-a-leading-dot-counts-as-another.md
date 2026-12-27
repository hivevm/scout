# Ticket: An object identifier with a leading dot counts as another

<!-- Filed on 2026-12-27 from the backlog entry
     an-object-identifier-with-a-leading-dot-counts-as-another, by the maintainer's triage of that
     day, without a spec. The review of ticket 06 of revision-2026-12-24 found it. -->

## What to build

Since ticket 06 of revision-2026-12-24, `core_model::object_id::enterprise` reads one leading
dot as without it, so `.1.3.6.1.4.1.890.1` and `1.3.6.1.4.1.890.1` give the same enterprise
number, vendor, and serial prefix. The inventory still compares and writes the object identifier
as text:

- `objects_agree` compares the two forms as two, so a device known by weak identifiers alone is
  not recognized by the address it was asked at (`holder_for`) when one sighting carries the dot
  and the other does not;
- the `/object=…` part of the device id carries the identifier as it came, so the two forms give
  two device ids.

The session makes the inventory read the object identifier in one form, the form without the
leading dot, as `enterprise` reads it: one leading dot is dropped where the inventory takes the
object identifier of a sighting, and several leading dots stay as they came. The SNMP reader
writes the form without the dot today, so no device id of such a reader changes.

## Acceptance criteria

- [ ] Given a device known by weak identifiers alone, sighted at one address with the object
  identifier `1.3.6.1.4.1.890.1.15`, when a later sighting at that address with weak identifiers
  alone carries `.1.3.6.1.4.1.890.1.15`, then the inventory lists one device, not two.
- [ ] Given a device known by weak identifiers alone whose first sighting carries
  `.1.3.6.1.4.1.890.1.15`, when the inventory derives it, then its device id ends in
  `/object=1.3.6.1.4.1.890.1.15`, the id the form without the dot gives (a test pins this id).
- [ ] Given the existing tests of `mod-inventory` and of the workspace, when they run, then they
  pass unchanged.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/mod-inventory/src/sighting.rs` (`Sighting::object_id`, where the inventory takes
  the object identifier), or `crates/mod-inventory/src/identity.rs` (`objects_agree`) and
  `crates/mod-inventory/src/output.rs` (the `/object=…` part of the device id in `anchor`), and
  `crates/mod-inventory/tests/identity.rs`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  API-devices-merge-by-identifier-strength names `crates/mod-inventory/` and decides the device id
  of a device known by weak identifiers alone.
- `enterprise` and its doc in `crates/core-model/src/object_id.rs`, read only: the one reading of
  a leading dot that this ticket copies.
- `dotted` in `crates/adapter-snmp/src/read.rs`, read only: the form the SNMP reader writes.
- The seam: the deriver of `mod-inventory` through `crates/mod-inventory/tests/identity.rs`, with
  its constants `ZYXEL`, `A`, and `B`, and its tests of weak identifiers as the golden path.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The tests decide criteria 1 to 3: the two new cases of
  `crates/mod-inventory/tests/identity.rs` and the suite. The gate decides criterion 4.
- The scope is the reading of one field in `mod-inventory`. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red test, a device id of an existing test that changed, or two
  devices for the two forms. The revert undoes it. The new case that pins the device id of the
  dotted form, and the case of one device for both forms, prove it right.
- Stop: the session writes what it found here and hands off where an existing test's device id
  would change, where a clause of API-devices-merge-by-identifier-strength would have to change
  or reads otherwise, or where the checks stay red after three attempts.
