# Ticket: Find a device by its identifiers in one place

<!-- Filed by the design revision of 2026-12-23. Finding: a concept spread over several modules.
     Evidence: finding 9 of the first review of ticket 04 of snmp-discovery and lesser finding 5 of
     its third, and the rework 0424920 "a weaker identifier names no device a stronger one
     contradicts", which re-derived in mod-topology a rule mod-inventory already held. -->

## What to build

Which device a set of identifiers names is decided twice today. `mod-inventory` decides it by the
identity rules of the spec when it groups sightings. `mod-topology` decides it again in
`Devices::find` of `crates/mod-topology/src/lib.rs`, over the devices the inventory derived: the
strongest identifier that names one device, unless a stronger one the device holds contradicts
it. ARC-ports-and-adapters §6 keeps `mod-topology` from calling `mod-inventory`, so the rule was
written a second time, and the review of ticket 04 found the copy too loose before it was
reworked.

Move the lookup of a device among derived devices by a set of identifiers into `core-model`,
beside `Device` and `identifier::strength`, as a pure function both domain modules may call.
`mod-topology` uses it in place of `Devices::find`. Where `mod-inventory` recognises a sighting
against devices already derived, it uses it too, if the same rule applies there; where it does not,
the ticket says why in the doc comment of the function, so that a third module picks the right one.

The behaviour stays: the suites of `mod-topology` and `mod-inventory` pass unchanged.

## Acceptance criteria

- [ ] Given the suites of `crates/mod-topology/tests/` and `crates/mod-inventory/tests/` as they
      stand, when the lookup moves, then both pass without a changed test.
- [ ] Given devices A holding chassis ID X and name a, and C holding chassis ID Y and name c, when
      the lookup is asked for chassis ID Z and name c, then it names no device, as the test of the
      rework 0424920 decides today.
- [ ] Given an identifier two devices hold, when the lookup is asked for it alone, then it names
      no device.
- [ ] Given the tree, when `grep -n "fn find" crates/mod-*/src/` runs, then no domain module holds
      a lookup of a device by identifiers of its own.

## Read first

- Touches: `crates/core-model/src/device.rs`, `crates/core-model/src/kinds.rs`,
  `crates/mod-topology/src/lib.rs`, `crates/mod-inventory/src/identity.rs`
- ADRs: [ARC-ports-and-adapters §5](../../adr/ARC-ports-and-adapters.md),
  [ARC-ports-and-adapters §6](../../adr/ARC-ports-and-adapters.md), ARC-protobuf-schemas.
- Glossary: Device, Strong identifier, Placeholder.
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- docs/plan/snmp-discovery/16-topology-links-stored.md

## Mode

unattended

- A test decides it: the suites of both modules as they stand, and the criteria above.
- Its scope is two domain modules and `core-model`; a wrong result costs one revert.
- It touches no credential code (DEV-agent-harness).
- A wrong result shows as a failing test of either suite; the pinned suites prove it right.
- Stop: when the rule of `mod-inventory` and that of `mod-topology` turn out to differ in a case
  that a test of either suite decides, the session stops, writes the case here, and hands off.
