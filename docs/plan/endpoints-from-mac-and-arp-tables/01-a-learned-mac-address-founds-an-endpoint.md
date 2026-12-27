# Ticket: A MAC address a switch learned founds an endpoint (tracer bullet)

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. The tracer
     bullet: the first path through the new ground, from an agent of the simulator through the
     reader, the store, and the inventory to the REST list of devices. Every value here is a
     documentation value. -->

## What to build

A run over a switch that gives BRIDGE-MIB's forwarding table lists, beside the switch, one
endpoint per learned MAC address that no device holds, known by the identifier `learned-mac`.

- The kind `topology.forwarding/1` with its schema, its recorded bytes, and its constant in the
  kinds of `core-model` (clauses 1, 3, 4 of API-forwarding-and-resolution-entries).
- The agents of the simulator serve `dot1dBasePortTable` and `dot1dTpFdbTable` from what a test
  gives them (clause 15).
- The reader reads both tables after the neighbour tables, maps each bridge port to its interface,
  and sends one observation per entry, a table read to its end a complete list, a table cut off
  incomplete with its failure (clauses 5, 6, 7, 9, and 11 for the BRIDGE-MIB statuses). It reads
  the port map only where the forwarding table has a row (clause 9).
- `crates/fuzz` gains a target for the reading of BRIDGE-MIB's forwarding table and its port map,
  through the seam of the feature `fuzzing`, with seeds and a replay test (clause 16). One seed
  holds a row whose index gives no MAC address of six bytes, sent with `mac` empty (clause 14).
- `core-model` names `learned-mac` and the MAC addresses that name no device
  (clauses 1, 2 of API-endpoints-by-learned-mac).
- The inventory reads the learned forwarding entries in force, makes one sighting per MAC address
  and run, joins it to the device that holds its `learned-mac`, else founds an endpoint
  (API-endpoints-by-learned-mac §3 for forwarding entries, clauses 4, 6, 7). Ticket 02 adds the
  lookup of a MAC address a device holds as its own (clause 5); until then a MAC address that no
  `learned-mac` holds founds an endpoint.
- The glossary gains *Forwarding entry* and *Learned MAC address*, and *Endpoint* widens. The
  entries of `core-model`, `mod-inventory`, and `adapter-snmp` in `docs/ARCHITECTURE.md` say what
  they now read and found.
- From this ticket on, every run stores `topology.forwarding/1`, which `simulator record` does not
  know until ticket 10. No run can be recorded in between (the spec, *Existing behaviour*).

## Acceptance criteria

- [ ] Given an agent of the simulator whose forwarding table holds three learned entries at two
      bridge ports, mapped to interfaces 1 and 2, when the reader reads it, then it sends three
      complete `topology.forwarding/1` observations under the switch's subject, each with its MAC
      address, interface index, bridge port, and status `learned`. The test
      `a_forwarding_table_read_to_its_end_is_a_complete_list_of_one_observation_per_entry` of
      `crates/adapter-snmp/tests/forwarding.rs` decides it.
- [ ] Given an agent with an empty forwarding table, and one that serves no BRIDGE-MIB at all, when
      each is read, then each sends one complete observation that sets nothing:
      `an_empty_forwarding_table_is_one_complete_observation_that_sets_nothing`.
- [ ] Given an agent whose forwarding table is cut off, when it is read, then its observations are
      incomplete and a `collect.failure/1` names the step and says the target answered:
      `a_forwarding_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered`.
- [ ] Given a bridge port 7 mapped to interface 3, and one mapped to none, when read, then the
      entries carry 3 and 0 and keep their bridge ports:
      `a_bridge_port_is_read_as_its_interface_index`.
- [ ] Given an agent whose forwarding table holds a row whose index gives five bytes where a MAC
      address has six, when read, then that entry is sent with `mac` empty and keeps its bridge
      port: `a_forwarding_entry_whose_index_gives_no_mac_address_is_sent_with_mac_empty`.
- [ ] Given an agent with an empty forwarding table and a port map, when read, then no request
      reads the port map: `a_map_is_read_only_where_its_forwarding_table_has_a_row`.
- [ ] Given a forwarding list in force with a learned entry of `00:00:5e:00:53:01`, when the
      inventory derives, then it lists an endpoint with the identifier `learned-mac` of that MAC
      address and the entry as evidence:
      `a_learned_mac_address_no_device_holds_founds_an_endpoint` of
      `crates/mod-inventory/tests/endpoints.rs`.
- [ ] Given the same entry in a second run, when the inventory derives from its earlier results,
      then it lists the same endpoint with the same identifier:
      `the_same_learned_mac_address_in_a_later_run_stays_one_endpoint`.
- [ ] Given entries of `01:00:5e:00:00:01`, `ff:ff:ff:ff:ff:ff`, `00:00:5e:00:01:01`, and
      `00:00:00:00:00:00`, when the inventory derives, then no endpoint is founded:
      `a_group_or_virtual_router_mac_address_founds_no_endpoint`.
- [ ] Given the same observations derived twice from no results, then the endpoints get the same
      identifiers: `the_endpoints_of_the_same_entries_get_the_same_identifiers`.
- [ ] Given a run over an agent of the simulator at `127.0.0.1` with two learned entries, wired by
      `app` on a SQLite file, when the run completes, then `GET /api/v1/devices` lists the switch
      and two endpoints, each with its `learned-mac`. The test
      `a_run_over_a_switch_lists_the_endpoints_it_learned` of `crates/app/tests/run.rs` decides it.
- [ ] Given the recorded bytes of `topology.forwarding/1`, the test of `core-model` that decodes
      every kind decodes them.
- [ ] Given the fuzz target, when `cargo test -p adapter-snmp --test fuzz_replay` runs, then it
      replays its seeds; the replay test cites `Verifies: API-forwarding-and-resolution-entries
      Q-8`.
- [ ] Given each new test, the line above it cites `Verifies:` with
      API-forwarding-and-resolution-entries for the reader and API-endpoints-by-learned-mac G-5
      for the inventory, and G-9 for the run.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0: no existing test changes.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/core-model/src/credential.rs` shows nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `schema/scout/topology/forwarding/v1/`, `crates/core-model/src/kinds.rs`,
  `crates/core-model/` (the test of the recorded bytes), `crates/adapter-snmp/src/` (the reader,
  `mib.rs`, `simulator.rs`, `fuzzing.rs`), `crates/adapter-snmp/tests/forwarding.rs`,
  `crates/adapter-snmp/tests/fuzz/`, `crates/adapter-snmp/tests/fuzz_replay.rs`, `crates/fuzz/`,
  `crates/mod-inventory/src/`, `crates/mod-inventory/tests/endpoints.rs`,
  `crates/app/tests/run.rs`, `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`.
- `docs/adr/API-forwarding-and-resolution-entries.md` and
  `docs/adr/API-endpoints-by-learned-mac.md`,
  whole.
- The spec, *Implementation decisions*, the first two bullets.
- RFC 4188 for `dot1dBasePortIfIndex`, `dot1dTpFdbAddress`, `dot1dTpFdbPort`, `dot1dTpFdbStatus`:
  read each arc from the RFC text.
- Glossary: device, endpoint, identifier, observation, complete list, sighting.
- `docs/CONVENTIONS.md`, whole.
- `docs/adr/OPS-rust-toolchain-gated-by-nuc.md` clauses 10, 14, for the fuzz target.
- The golden path: the reading of the neighbour tables (`neighbours.rs` of the adapter and its
  test), the existing fuzz targets with their seeds, the sightings of `mod-inventory`, and
  `a_run_finds_two_neighbours_and_leaves_the_excluded_agent_alone`
  of `run.rs`.
- The seams: the reader through its tests against the agents; the inventory's `Deriver`; the REST
  API of a run.

## Blocked by

- None (can start immediately)

## Mode

unattended. The flip of API-forwarding-and-resolution-entries and API-endpoints-by-learned-mac
to accepted follows this ticket (point 31). The conditions of NUC-large-work-is-planned §10, each
answered:

- Tests decide criteria 1 to 13; a search and `nuc gate` decide the last three.
- The scope is a new kind, a new reading, and a new rule of the inventory beside the old ones. A
  wrong result costs one revert.
- It changes no ADR and not the specification (DEV-agent-harness-of-three §1). It reads no
  credential beyond what the reader already holds, and stores, encrypts, decrypts, assigns, or
  hands out none (clause 11). It is the one open ticket of the plan, worked in sequence (point 8).
- A wrong result shows as a missing or extra observation, a device too many, or an existing test
  of the reader, the identity rules, or the runs failing. Criteria 1, 7, and 11, seen to fail
  before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - the maintainer sent API-forwarding-and-resolution-entries or API-endpoints-by-learned-mac back
    or superseded it, or its text changed since the plan landed on `main` other than by its flip to
    accepted: the session does nothing else;
  - a criterion needs an ADR, the specification, or another schema than the new one changed;
  - an existing test has to change an assertion;
  - the RFC text names an object differently from the ADR;
  - `nuc gate` is still red after three attempts at one cause.
