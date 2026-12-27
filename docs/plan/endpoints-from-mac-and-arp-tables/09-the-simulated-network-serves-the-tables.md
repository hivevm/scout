# Ticket: The simulated network serves forwarding and resolution tables

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. Point 5 of the
     maintainer's answers: the simulator generates the tables first. Every value here is a
     documentation value. -->

## What to build

`simulator serve` gives each generated device a forwarding table and a resolution table that
agree with the network it generates, so that a run over it derives endpoints, their derived links,
and their resolved addresses, and the load test can measure Q-5 with the tables.

- A flag `--endpoints <k>`, default 0, gives each device `k` endpoints at access ports of its own,
  each with a MAC address and an IPv4 address made from the seed and the device's place.
- With `k` above 0, each device's forwarding table holds its own MAC address as `self`, the MAC
  addresses of the other devices learned at the ring port that leads to them, and its endpoints
  learned at their access ports. Its resolution table resolves the addresses of its endpoints.
- With `k` at 0, the devices serve no table, so the load test measures the cost of the empty
  readings alone: eight requests more per device, and two more stored observations
  (API-forwarding-and-resolution-entries, *Consequences*).
- The module doc of the simulator, its usage line, and the entry of `simulator` in
  `docs/ARCHITECTURE.md` name the flag. `scripts/load-test.sh` passes `--endpoints` only where its
  caller sets it, and its self-test holds that.

## Acceptance criteria

- [ ] Given `network(4, 127.0.0.1, seed)` with 2 endpoints per device, when its devices serve and a
      run wired by `app` queries them, then the REST lists show 8 endpoints, each with one derived
      link at an access port and its resolved address, and no derived link between two devices of
      the ring, since LLDP reports there: `a_run_over_the_network_derives_its_endpoints` of
      `crates/simulator/tests/`.
- [ ] Given the same seed twice, then the same tables: `the_same_seed_gives_the_same_tables`.
- [ ] Given 0 endpoints, then each device serves no forwarding and no resolution table:
      `no_endpoints_serve_no_tables`.
- [ ] Given the self-test of `scripts/load-test.sh`, when it runs, then it passes, with and without
      the variable that sets `--endpoints`.
- [ ] Given each new test, the line above it cites the ADRs whose rules it derives through, with
      G-9 and G-10.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/simulator/src/lib.rs`, `crates/simulator/src/main.rs`, `crates/simulator/tests/`,
  `crates/adapter-snmp/src/simulator.rs` where a `Device` of the agents needs the tables,
  `scripts/load-test.sh` and its self-test, `docs/ARCHITECTURE.md`.
- The ADRs whose rules the run derives through: `docs/adr/API-forwarding-and-resolution-entries.md`
  clause 15, `docs/adr/API-endpoints-by-learned-mac.md`,
  `docs/adr/ARC-links-derived-from-forwarding-tables.md`.
- The golden path: the ring and the chord of `network`, and the tests of `simulator`.
- The seam: the binary's network served to a run wired by `app`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/05-two-switches-get-a-derived-link.md
- docs/plan/endpoints-from-mac-and-arp-tables/12-a-device-lists-its-resolved-addresses.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 5, a search and `nuc gate` the last.
- The scope is the simulator, a binary of the role other, and one flag of the load-test script. A
  wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as endpoints missing in criterion 1 or a load-test self-test failing.
  Criterion 1, seen to fail before the change, proves it right.
- The load test itself runs on the maintainer's instruction alone. The session does not run it; the
  hand-off names the command with `--endpoints` for the maintainer to measure Q-5.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  API-forwarding-and-resolution-entries, API-endpoints-by-learned-mac, or
  ARC-links-derived-from-forwarding-tables back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted, where criterion 1 shows a rule of tickets 01
  to 06 or 12 deriving wrongly (a finding for the backlog, not a fix here), or where `nuc gate` is
  still red after three attempts at one cause.
