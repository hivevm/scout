# Ticket: The simulator's forwarding tables grow with the square of the devices

<!-- Filed on 2026-12-29 from the backlog entry
     the-simulator-s-forwarding-tables-grow-with-the-square-of-the-devices, by the maintainer's
     triage of that day (Q1 (a): now, unattended, so that the Q-5 load run with
     LOAD_TEST_ENDPOINTS can follow), without a spec. The line numbers stand here as on ea144e91.
     The load run itself is not part of this ticket; it stays with the maintainer. -->

## What to build

`simulator serve --endpoints <k>` gives each device a forwarding table. `tables`
(`crates/simulator/src/lib.rs:170-206`) learns every other device of the network there, at the
ring port that leads to it (`:173-181`): `(0..count).filter(|&j| j != i)`. So the tables grow with
the square of the devices. 1,000 devices with 2 endpoints each hold about 400 MB resident against
19 MB without endpoints, so the 50,000 devices of Q-5 do not fit in memory, and a run over them
would store about 2.5 billion forwarding observations. The overview states this as a known limit
(`docs/ARCHITECTURE.md:444-455`), and the load test with `LOAD_TEST_ENDPOINTS` waits for it.

The session makes the tables grow linearly:

- **The table.** Each device learns only the devices of its LLDP neighbours, each at the port that
  faces it: the next device at `ge1`, the one before at `ge2`, and, where the network has a chord,
  the device `stride` places on at `ge3` and the one `stride` places back at `ge4`, as `network`
  makes the neighbours (`:128-136`). A device learned twice, as in a ring of two, is learned at
  `ge1` alone, as on the base. Its own MAC address as `self` and its endpoints at their access ports
  from `ge5` on stay as they are, and so do the resolution table and the salt of the addresses.
- **The uplinks.** Every ring port, and every chord port, stays an uplink by
  ARC-forwarding-links-only-beyond-doubt §4, since LLDP reports there, and an endpoint still gets
  its derived link at its access port alone.
  The run over the network is of four devices and has no chord. That a chord port stays an
  uplink is held by criterion 1, which places each chord device at the port where LLDP reports
  it, and by the first item of that clause.
- **The size.** A test holds that each table of a large network, such as 1,000 devices with 2
  endpoints each, holds at most four devices and its endpoints.
- **The documentation.** The module documentation of `crates/simulator/src/lib.rs` (`:9-15`) and
  the `simulator` entry of `docs/ARCHITECTURE.md` (`:444-455`) say what a device learns, and the
  entry loses its known limit of the square.

The unit test `each_device_learns_the_others_at_the_ring_port_that_leads_to_them` (`:285-328`)
pins what this ticket changes: the session rewrites it to the neighbours before it changes
`tables`, and says so in the hand-off. The load run of `scripts/load-test.sh` with
`LOAD_TEST_ENDPOINTS` is not part of the ticket, and neither is a change to that script.

## Acceptance criteria

- [ ] Given a network of 5 devices with 2 endpoints each, when its tables are made, then each
  device's forwarding table holds the next device at `ge1`, the one before at `ge2`, the devices
  of its chord at `ge3` and `ge4` where it has one, and its endpoints at `ge5` and `ge6`, and no
  other device.
- [ ] Given a network of 1,000 devices with 2 endpoints each, when its tables are made, then each
  forwarding table holds at most 4 devices and its 2 endpoints.
- [ ] Given those two tests, when they run against `tables` of the base, then both fail: the run
  is seen to fail before the change.
- [ ] Given the change, when `a_run_over_the_network_derives_its_endpoints`
  (`crates/app/tests/run.rs:971`) runs, then it passes unchanged: no derived link stands at a ring
  port, and every endpoint has its derived link at its access port.
- [ ] Given the change, when the tests of `crates/simulator` run, then every other existing test,
  `the_same_seed_gives_the_same_tables` and `no_endpoints_serve_no_tables`
  (`crates/simulator/tests/network.rs:47`, `:64`) among them, passes unchanged.
- [ ] Given the change, when `git grep -n 'square' -- docs/ARCHITECTURE.md` runs, then it prints
  no line of the `simulator` entry.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists
  `crates/simulator/src/lib.rs`, `docs/ARCHITECTURE.md`, and the deletion of this file, and
  nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/simulator/src/lib.rs`: the module documentation (`:1-18`), `network` where it
  draws the stride and makes the neighbours and the tables (`:84-161`), `tables` (`:170-206`), and
  the unit tests (`:222-344`); `docs/ARCHITECTURE.md`, the `simulator` entry (`:436-479`).
- Read only: `docs/adr/ARC-forwarding-links-only-beyond-doubt.md`, clauses 4 and 5 (`:151-168`);
  `crates/app/tests/run.rs`, `a_run_over_the_network_derives_its_endpoints` (`:971`);
  `crates/simulator/tests/network.rs`; `docs/SPECIFICATION.md`, Q-5 (`:157`); the `Bridge` of
  `adapter_snmp::simulator`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  API-forwarding-and-resolution-entries for what a forwarding table holds.
- The glossary: *Endpoint*, *Link*, *Observation*.
- The golden path: ticket 09 of endpoints-from-mac-and-arp-tables (2a3ea45e), which made the
  tables, and its unit test of what each device learns.
- The seam: `simulator::network` and its `Tables`, and the run over the network of
  `crates/app/tests/run.rs`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The unit tests decide criteria 1 and 2, and their run against the base criterion 3. The run over
  the network decides criterion 4, the tests of the simulator criterion 5, `git grep` criterion 6,
  `git diff --stat` criterion 7, and the gate criterion 8.
- The scope is one function of the simulator, its tests, and one entry of the overview. A wrong
  result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a table that still holds a device beyond the neighbours, a derived link
  at a ring port, a device learned at a port where LLDP reports another, an endpoint without its
  derived link, another seed's tables that change otherwise than by the learned devices, or a line
  outside the two files. The revert undoes it. The unit tests, red on the base and green after,
  and the run over the network prove it right.
- Stop: the session writes what it found here and hands off where a port would stop being an
  uplink or an endpoint would get another link; where `scripts/load-test.sh`, the adapter's
  `Bridge`, or an ADR would have to change; where the load run would be needed to decide a
  criterion; or where the checks stay red after three attempts.
