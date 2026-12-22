# Ticket: Links derived from LLDP and CDP neighbour reports

## What to build

`mod-topology` derives links from `topology.neighbor/1` observations and the devices of the
inventory. A link has two ends, each a device and a port, its evidence, and a state: confirmed,
one-sided, conflict, or stale. The local port of an LLDP report is resolved through the local
port table. A neighbour that was not queried is a placeholder.

## Acceptance criteria

- [ ] T1: Given A and B reporting each other, then there is one confirmed link.
- [ ] T2: Given only A reporting B, then the link is one-sided.
- [ ] T3: Given LLDP and CDP reporting the same pair, then there is one link with two pieces of
      evidence.
- [ ] T4: Given a neighbour no device matches, then the link ends at a placeholder, which becomes
      the device once one matches.
- [ ] T5: Given contradicting neighbours on the same port, then the link is a conflict.
- [ ] T6: Given several neighbours behind one port, then each is recorded and the port is marked
      shared.
- [ ] T7: Given a neighbour table read incompletely, then no link is removed.
- [ ] T8: Given a device that does not answer, then its links are stale, not deleted.
- [ ] T9: Given a device that reports itself as its neighbour, then a loop hint is recorded.
- [ ] R2: Given the recorded Zyxel LLDP port 23 with port ID "23" and ifIndex 23 named swp22,
      then the link ends at interface 23 (swp22), and no name is derived from the number.
- [ ] R3: Given a neighbour port ID that is a MAC address with the description "LAN:3", then the
      port shown is "LAN:3".
- [ ] R4: Given a neighbour that is not queried (a FRITZ!Box), then the link is one-sided and ends
      at a placeholder.
- [ ] R5: Given ports with a description but no LLDP neighbour, then no link is derived and the
      description is kept.

## Read first

- Touches: `crates/mod-topology/`, `crates/core-model/`, `crates/app/`
- Glossary: Link, Placeholder, Evidence, Stale, Complete list, Device.
- The golden path in `docs/ARCHITECTURE.md`; the spec's section *Links*.
- Seam: the deriver of the domain module, fed with generated observations and the devices of the
  inventory.

## Blocked by

- docs/plan/snmp-discovery/03-inventory-identity.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one domain module, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong link shows in the cases T1–T9 and R2–R5, which prove it right;
- stop: past three failing attempts at one criterion, or a case the link rules do not decide, the
  session writes its state and the open case here and hands off.
