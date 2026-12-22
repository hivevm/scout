# Ticket: A complete list of components replaces the earlier one in the inventory

## What to build

`mod-inventory` keeps the components and the chassis serial numbers of a device as a union that
never shrinks, and it never reads whether a list was read to its end. Once the SNMP adapter sends
complete lists, the inventory follows them: a complete list of components replaces the earlier
one, and an incomplete list only adds.

## Acceptance criteria

- [ ] Given a stack of S1, S2, and S3, when a complete list names S1, S2, and S4, then the device
      lists S1, S2, and S4, and S3 is gone from its serial numbers and components.
- [ ] Given the same stack, when an incomplete list names only S1, then the device still lists
      S1, S2, and S3.
- [ ] Given a module removed and its slot empty in a complete list, then the module is no longer
      listed, and the change keeps its evidence.

## Read first

- Touches: `crates/mod-inventory/`
- Glossary: Complete list, Device, Evidence, Sighting.
- The golden path in `docs/ARCHITECTURE.md`; the spec's sections *Device identity* and
  *Observation kinds*.
- Seam: the deriver of the domain module, fed with generated observations.

## Blocked by

- docs/plan/snmp-discovery/08-snmp-inventory.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one domain module, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong list shows in the criteria's tests, which prove it right;
- stop: past three failing attempts at one criterion, the session writes its state here and hands
  off.
