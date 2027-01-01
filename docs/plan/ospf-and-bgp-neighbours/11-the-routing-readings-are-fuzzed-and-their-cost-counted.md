# Ticket: The routing readings are fuzzed, and their cost is counted

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The parsers of device data
     get their fuzz targets (Q-8), and a test counts what the three tables cost a device without
     them, in place of a load test (decision 11 of the maintainer's answers of 2027-01-01). Every
     value here is a documentation value. -->

## What to build

Each of the three routing readings has a fuzz target, and a test pins the cost of the readings on
a device that runs neither protocol. This implements API-routing-neighbours, clauses 14 and 16:

- `crates/fuzz` gains a target for the OSPF, the OSPFv3, and the BGP reading, through the seam of
  the adapter's feature `fuzzing`, each with seeds replayed by the replay test (clause 16).
- A test counts, from what the agent sees, that a device without any of the three tables costs one
  request for each state column and none for another column or a scalar (clause 14).

The size is about 270 to 360 lines with this file's deletion, the binary seeds not counted: 50 to
80 lines per target with its replay, three times, the counting test, and this file.

## Acceptance criteria

- [ ] Given the fuzz targets, when `cargo test -p adapter-snmp --test fuzz_replay` runs, then it
      replays the seeds of the three new targets, and the test cites `API-routing-neighbours` and
      Q-8. `cargo +<pinned nightly> fuzz build --fuzz-dir crates/fuzz` builds them, where the
      nightly is installed (clause 16).
- [ ] Given an agent that serves none of the three tables, when read, then one request each reads
      `ospfNbrState`, `ospfv3NbrState`, and `bgpPeerState`, and no request reads another column or
      scalar of OSPF-MIB, OSPFV3-MIB, or BGP4-MIB. A test in `crates/adapter-snmp/tests/` cites
      `Verifies: API-routing-neighbours Q-5` (clause 14).
- [ ] Given the tests that count the requests of a device without the other tables, when they run,
      then they pass unchanged.
- [ ] Given the change, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md` shows
      nothing, `git diff <base>...HEAD -- crates/*/tests/` removes no line, and `nuc gate`
      passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/fuzz/`, `crates/adapter-snmp/src/fuzzing.rs`,
  `crates/adapter-snmp/tests/fuzz_replay.rs`, `crates/adapter-snmp/tests/fuzz/`,
  `crates/adapter-snmp/tests/`.
- `docs/adr/API-routing-neighbours.md`: clauses 14, 16, and *Enforcement*.
- `docs/adr/OPS-rust-toolchain-gated-by-nuc.md` clause 10.
- The golden path: the fuzz target of the spanning tree reading and its seeds; the test that counts
  the requests of a device without a VLAN table.
- The seam: the adapter's feature `fuzzing`; the reader against the agents of the simulator.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/03-a-router-s-ospfv3-neighbours-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/04-a-router-s-bgp-peers-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/10-an-ospf-neighbour-s-interface-and-state-are-sent.md
- docs/plan/ospf-and-bgp-neighbours/12-a-bgp-peer-s-state-and-identifier-are-not-guessed.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 3, a diff and `nuc gate` the last.
- The scope is three fuzz targets and one counting test. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the store, and touches no credential code
  (DEV-agent-harness-of-three §1 and §11). One open ticket, worked in sequence.
- A wrong result shows as a seed that does not replay or a count a test finds wrong. Criterion 2,
  seen to fail with a column read on every device, proves it right.
- Stop: the session writes what it found here and hands off where a fuzz target finds a crash
  whose fix changes a clause of the ADR, where an existing test must change, or where `nuc gate` is
  still red after three attempts at one cause.
