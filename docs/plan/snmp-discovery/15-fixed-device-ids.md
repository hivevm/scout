# Ticket: A device keeps the identifier it got when it was first seen

## What to build

The maintainer decided on 2026-12-22 that a device gets its identifier when it is first seen and
keeps it. Today `mod-inventory` computes the identifier from the best identifiers a device holds,
so it changes when a stronger one arrives, when a stack gains a unit, or when two devices share
their best identifier. The API of ticket 06 hands identifiers out, so they must not change.

A domain module stays free of I/O and of a clock, so it cannot remember. The core hands each
deriver its own earlier results with the observations, and the deriver keeps the identifier of
each device it recognizes again. A new device takes an identifier derived from the first
observation that founded it, without randomness. A merge keeps the older identifier and records
the other as an alias. A split keeps the identifier on one side and gives the other a new one.

Corrections by hand then name devices by their fixed identifiers. That closes the gap ticket 03
leaves: the undo of a merge whose side is known by an address alone lasts only while the device
stays at that address.

## Acceptance criteria

- [ ] Given a device known by its address, when it later answers with a serial number, then it
      keeps its identifier.
- [ ] Given a stack, when a unit with a smaller serial number joins it, then it keeps its
      identifier.
- [ ] Given two devices merged, then the device keeps the identifier of the one seen first, and
      a query by the other identifier finds it.
- [ ] Given a merged device split by hand, then one side keeps the identifier and the other gets
      a new one, and both stay apart in later runs, also after one of them moved to another
      address.
- [ ] Given the observations a device was founded on pruned after the retention, when the next
      batch is derived, then the device keeps its identifier.
- [ ] Given the same observations derived twice from an empty repository, then the identifiers
      are the same both times.

## Read first

- Touches: `crates/core-app/`, `crates/core-model/`, `crates/mod-inventory/`,
  `crates/adapter-memory/`, `crates/adapter-sqlite/`, `schema/`
- Glossary: Device, Identifier, Sighting, Evidence.
- ARC-ports-and-adapters §9 (a domain module derives from its input alone);
  the SQLite ADR of ticket 02 (the unit of work of a batch and its derivation).
- The golden path in `docs/ARCHITECTURE.md`; the spec's section *Device identity*.
- Seam: the deriver of the domain module, fed with generated observations and its earlier
  results; the repository contract for the earlier results.

## Blocked by

- docs/plan/snmp-discovery/02-sqlite-repository.md
- docs/plan/snmp-discovery/03-inventory-identity.md

## Mode

unattended —
- a test decides each criterion;
- the scope is the derive input of the core, one domain module, and the repository's results; a
  wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong identifier shows in the criteria's tests, which prove it right;
- stop: past three failing attempts at one criterion, or a case the rules above do not decide,
  the session writes its state and the open case here and hands off.

## State

Stopped on 2026-12-22 before any code, by the instruction that started the session: the change to
the derive input is architecture-relevant beyond ARC-ports-and-adapters and
API-sqlite-transaction-per-batch. Derived results stop being output that could be derived anew
from observations. They become state that a later derivation reads back, and every adapter and
every domain module must carry it. The proposed ADR is
`docs/adr/ARC-derivers-read-their-earlier-results.md`, in commit e67e2a0.

Next session, once the maintainer has reviewed the ADR:

- Paths checked against the tree: all six under *Touches* exist. The SQLite adapter keeps devices
  in the table `devices` per `(module, derive_scope)`, with the body as a `StoredDevice`
  (`crates/adapter-sqlite/src/lib.rs`). An alias needs a new field there and in
  `core_model::Device`. The device filter has no field for an identifier yet.
- The identifier today is `anchor` in `crates/mod-inventory/src/output.rs`, with `~n` for a
  collision. The doc comment of `DeviceId` in `crates/core-model/src/device.rs` documents why it
  is not stable. Both change with this ticket.
- Open case the rules above do not decide: whether a query by an alias belongs in this ticket's
  repository contract or in ticket 06's API. The criterion "a query by the other identifier finds
  it" needs at least the repository's side.
