# Ticket: A neighbour's unspecified management address is left out where it is read

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery, from
     the backlog entry `a-neighbour-s-management-addresses-include-0-0-0-0.md`, which the commit
     that files this ticket deletes (NUC-large-work-is-planned §8). The maintainer made the entry a
     ticket in answer to question 5 of the revision. The entry observed: the SNMP adapter leaves
     the unspecified and loopback addresses out of a device's own address tables since
     2026-12-24, but not out of the management addresses its neighbours announce by LLDP or CDP.
     `mod-discovery` makes two reports that share an address one device. So two neighbours that
     each announce `0.0.0.0` beside their real address are joined, and the second is never
     queried. If one of the joined addresses lies in an exclusion, both are kept out.
     `mod-topology` turns each management address into an `address` identifier of the neighbour,
     so the two may meet as one placeholder too. -->

## What to build

A neighbour that announces the unspecified address, `0.0.0.0` or `::`, among its management
addresses by LLDP or by CDP arrives without it, with its other management addresses as before.
So two neighbours that each announce it are no longer joined by it in discovery or in the
topology.

`adapter-snmp` leaves the address out where it reads it: the LLDP management addresses of
`lldpRemManAddrTable` and the CDP address of a neighbour, in
`crates/adapter-snmp/src/neighbours.rs`.
A loopback address stays: the devices of the simulator live on `127.0.0.0/8` and announce such
addresses as the management addresses of their neighbours, which the load test and the
end-to-end tests of `app` need. So this rule is not the one `of_device` of
`crates/adapter-snmp/src/read.rs` applies to a device's own addresses.

## Acceptance criteria

- [ ] Given an LLDP neighbour whose management addresses are `0.0.0.0`, `::`, and an address
      of documentation, when the adapter reads it, then the neighbour arrives with the address
      of documentation alone.
- [ ] Given a CDP neighbour whose address is `0.0.0.0`, when the adapter reads it, then the
      neighbour arrives, with its device ID and port, and with no management address.
- [ ] Given an LLDP neighbour and a CDP neighbour that each announce an address of
      `127.0.0.0/8`, when the adapter reads them, then each keeps that address.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes, and when
      `git diff --numstat origin/main -- crates/adapter-snmp/tests/neighbours.rs | awk '$2 != 0'`
      runs, then it finds nothing.

## Read first

- Touches: `crates/adapter-snmp/src/neighbours.rs` (`management_address`, `cdp_address`, and
  their callers in the LLDP and CDP tables), `crates/adapter-snmp/tests/neighbours.rs`.
- The golden path: `of_device` in `crates/adapter-snmp/src/read.rs`, and its tests
  `an_unspecified_or_loopback_address_an_agent_lists_is_no_address_of_the_device` and its
  neighbours in `crates/adapter-snmp/tests/inventory.rs`.
- The seam of the tests: the helpers `with_lldp_neighbours`, `with_cdp_neighbour`, and
  `with_neighbour` of `crates/adapter-snmp/tests/neighbours.rs`, and
  `a_cdp_address_arrives_by_its_protocol_and_its_length`.
- The specification's *Provenance* constraint: no value of a real device enters a test, a
  message, or the hand-off. The tests take addresses of documentation (RFC 5737, RFC 3849).

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- Tests of the adapter decide criteria 1 to 3, and the checks and the search criterion 4.
- The scope is the reading of the neighbour tables in one file of `adapter-snmp` and its tests;
  a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work: it reads
  answers and handles no credential. It counts as one ticket under the cap of three.
- A wrong result shows as a neighbour lost, or a loopback address left out, which criteria 1 to
  3 and the end-to-end tests of `app` over the simulator catch; the revert undoes it.
- Stop: the session writes what it found here and hands off in any of these cases:
  - an end-to-end test or the load test of the simulator would have to change;
  - a line of `crates/adapter-snmp/tests/neighbours.rs` that stands at the base would have to
    change;
  - `mod-discovery` or `mod-topology` would have to change for the criteria to hold;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
