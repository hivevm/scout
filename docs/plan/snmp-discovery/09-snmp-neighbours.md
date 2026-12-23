# Ticket: SNMP adapter reads LLDP and CDP neighbour tables

## What to build

The SNMP adapter also reads the LLDP neighbour table with its local port table, and the CDP cache,
and delivers `topology.neighbor/1` observations: local port, neighbour identifiers (chassis ID,
port ID and its subtype, system name, management addresses), neighbour port description, and the
protocol. A table read to its end is a complete list. A table read to its end with no rows is a
complete, empty list, and the adapter sends it in the form ticket 14 gives it, so that it
replaces the device's earlier list of that protocol.

Carried over from ticket 14:

- The LLDP and CDP observations of one subject go in one batch. The repository's key (scope,
  subject, kind) has no protocol, so both tables of one subject and run are one list to it. With
  one table complete and the other cut off, the list follows an incomplete entry and the entry
  follows a complete row, so both are stored again in every run. Ticket 16 decides whether the
  key gets the protocol.
- The marker of an empty list, a payload that sets the protocol alone, needs a protocol field
  whose zero value is no protocol; otherwise an empty LLDP list encodes to the empty payload.
  `mod-topology` reads such a payload as "names no neighbour"; it cannot reuse the inventory's
  test for an empty payload.

## Acceptance criteria

- [ ] Given an agent serving an LLDP neighbour table, then one observation per neighbour arrives
      with the local port from the local port table, the chassis ID, the port ID with its subtype,
      and the management addresses.
- [ ] Given an agent serving a CDP cache, then one observation per neighbour arrives with the
      device ID, the port, and the address.
- [ ] Given a local LLDP port number that differs from the interface index, then the observation
      names the local port as the local port table names it.
- [ ] Given a neighbour port ID that is a MAC address with a description, then the observation
      carries both.
- [ ] Given an agent whose LLDP neighbour table is read to its end with no rows, then a complete,
      empty list of LLDP arrives, in the form of ticket 14.
- [ ] Given an agent without LLDP or CDP tables, then no failure is recorded and the lists are
      complete and empty, in the form of ticket 14.

## Read first

- Touches: `crates/adapter-snmp/`
- Glossary: Link, Complete list, Identifier.
- The spec's section *Links*; LLDP-MIB (IEEE 802.1AB) and the CDP MIB of the vendor's
  documentation, with their origin noted.
- Seam: the scan dispatch port against the SNMP agent of async-snmp in the test process.

## Blocked by

- docs/plan/snmp-discovery/08-snmp-inventory.md
- docs/plan/snmp-discovery/14-complete-component-lists.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one adapter, and a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong reading shows in the agent tests, which prove it right;
- stop: past three failing attempts at one criterion, the session writes its state here and hands
  off.
