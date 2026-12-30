# Ticket: The first run founds its devices in linear time

<!-- Filed on 2026-12-30 from the Q-5 load test of that day, on the maintainer's yes
     (NUC-large-work-is-planned §8). -->

## What to build

The load test of Q-5 over 50,000 simulated devices with `LOAD_TEST_ENDPOINTS=10` did not
complete its first run: every device was queried in about 20 minutes, and the server then spent
more than five hours in one thread at full load, founding no device, while the API answered no
request. Shorter runs with ten endpoints per device show the cause grows with the square of the
devices in the first run alone:

| devices | devices listed | run 1 | run 2 |
|---|---|---|---|
| 1,000 | 11,000 | 37 s | 29 s |
| 2,000 | 22,000 | 94 s | 56 s |
| 5,000 | 55,000 | 511 s | 151 s |
| 10,000 | 110,000 | 1,996 s | 291 s |

Run 2 queries as many devices and stays linear, at about 34 devices per second; so the cost is in
what the first run does and the second does not: founding devices and endpoints that no earlier
result holds. Extrapolated, run 1 of 50,000 devices takes about 14 hours, against the four of Q-5.

After this ticket the first run grows about linearly with the devices, and the step that grew with
their square is named in the hand-off with its evidence.

## Acceptance criteria

- [ ] Given the server, when the first runs of `scripts/load-test.sh --devices 2000` and
  `--devices 5000` with `LOAD_TEST_ENDPOINTS=10` are measured step by step (by timings the
  session adds for the measure and removes before the hand-off, or by a profiler where one is
  installed), then the
  hand-off names the step whose time grows with the square of the devices, with the timings that
  show it at two sizes.
- [ ] Given a test at the seam of that step, with a count the test sees (comparisons, lookups,
  or reads of a fake store), never the clock, when the founded devices double, then the count
  grows at most 2.5 times, where the step before the fix grows about four times; the test is seen
  to fail before the fix.
- [ ] Given the fix, when `LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh --devices 5000` and
  `--devices 10000` run, then run 1 of 10,000 takes at most 2.5 times run 1 of 5,000; the hand-off
  shows both reports. The two runs follow each other, with no other load test and no build on the
  machine.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, and every existing
  test passes unchanged.

## Read first

- Touches: found by the measure; expected in `crates/mod-inventory/src/` (the founding of devices
  and endpoints, `identity.rs`), `crates/core-model/src/device.rs` (`Lookup`), or
  `crates/core-app/src/` (the derivation per wave). The ADRs that bind each path, by
  `nuc sense binding-adrs --compact` with a `--path` for each, and `--adr <ID>` for each prose ADR
  that binds the work.
- The glossary: *Device*, *Endpoint*, *Placeholder*, *Sighting*, *Run*. The seam: the inventory
  through its deriver from generated observations, or the seam of the step the measure finds.
- `docs/CONVENTIONS.md`: "A test decides by what it sees, never by the clock".
- Q-5 of `docs/SPECIFICATION.md`; the header of `scripts/load-test.sh`.
- The reports of the measure, as the dispatcher hands them: .scratch/load-curve/ of the main
  checkout.

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- A test with a count decides criterion 2, and `nuc check` and `nuc gate` criterion 4.
  Criteria 1 and 3 are measures of the load test, which no test decides: the hand-off shows
  their reports, and the maintainer reads them before the merge. The maintainer's yes to this
  ticket is the instruction the header of `scripts/load-test.sh` asks for, for runs of at most
  10,000 devices, one at a time on the machine.
- The scope is the one step and its test. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the schema of the store, and touches no
  credential code (clauses 1 and 11 of DEV-agent-harness-of-three). One open ticket under the
  cap of three (clause 9).
- A wrong result shows as an existing test that fails, or as a run 1 of 10,000 devices beyond
  2.5 times that of 5,000. One revert undoes it. Criterion 2, seen to fail before the fix, and
  the two reports of criterion 3 prove it right.
- Stop: the session writes what it found into this ticket and hands off where the fix would
  change what an accepted ADR decides, the schema of the store, or a result any existing test
  holds; where the step is not found after the measure at two sizes; where a run of the load
  test has not reported within one hour, which the session ends itself, since `call` has no
  time limit of its own before ticket 02 lands; where criterion 3 does not hold after the
  fix; or where the checks stay red after three attempts at one cause.
