# Ticket: Network-device inventory merged into devices by their identifiers

## What to build

`mod-inventory` derives devices from `inventory.system/1`, `inventory.component/1`,
`inventory.interface/1`, and `net.address/1` observations by the identity rules of the spec.
Each device lists its vendor, model, type, serial numbers, firmware, components, interfaces, and
addresses; each merge names its evidence. Vendor comes from the enterprise number of the
sysObjectID, model and type from what the system and the components answer. A merge or a split
set by hand is an observation of its own and wins.

## Acceptance criteria

- [ ] I1: Given a device with a serial number seen at a new IP address, when the inventory is
      derived, then it is one device with both addresses in its address history.
- [ ] I2: Given the same IP address with another serial number, then there is a new device, and
      the old one no longer holds that address.
- [ ] I3: Given one SNMP engine ID with two different serial numbers, then there are two devices
      and a conflict that names both.
- [ ] I4: Given a stack of three units, then there is one device with three serial numbers.
- [ ] I5: Given two devices sharing a VRRP or HSRP MAC address, then they are not merged.
- [ ] I6: Given two devices split by hand, when a new run reports them again, then they stay
      split.
- [ ] I7: Given one device answering on two addresses with the same engine ID, then it is one
      device.
- [ ] R1: Given the recorded answers of a device without ENTITY-MIB, then no failure is recorded,
      the device has no components, and its identity is its SNMP engine ID.
- [ ] Given a weak identifier alone, then no two devices are merged; a device with only an
      address is recognized again by the same address, scope, and sysObjectID.
- [ ] Every merge lists the observations it rests on, and undoing it restores both devices.

## Read first

- Touches: `crates/mod-inventory/`, `crates/core-model/`, `schema/` (the new kinds and their
  recorded bytes), the `Device` literal of `crates/adapter-memory/tests/`, and
  `docs/ARCHITECTURE.md`. `crates/app/src/` already wires the deriver and stays unchanged;
  ticket 02 changes `crates/app/` in parallel.
- Glossary: Device, Identifier, Subject, Evidence, Observation kind.
- The golden path in `docs/ARCHITECTURE.md`; the spec's sections *Device identity* and
  *Observation kinds*.
- Seam: the deriver of the domain module, fed with generated observations.

## Blocked by

- docs/plan/snmp-discovery/01-golden-path.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one domain module and its observation kinds, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong merge shows in the identity tests; the cases I1–I7 and R1 prove it right;
- stop: past three failing attempts at one criterion, or a case the identity rules do not decide,
  the session writes its state and the open case here and hands off.
