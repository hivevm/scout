# Ticket: The load test's option checks pass a number that wraps

<!-- Filed on 2026-12-28 from the backlog entry
     the-load-test-s-option-checks-pass-a-number-that-wraps, by the maintainer's triage of that day
     (point 8, a quick win), without a spec. The review of ticket 09 of
     endpoints-from-mac-and-arp-tables (round 2) found it. The line numbers stand here as on
     c6b5a26. -->

## What to build

`scripts/load-test.sh` checks `--devices`, `--seed`, and `--snmp-port` by the pattern `^[0-9]+$`
(`:65-67`) and the range of two of them in bash's arithmetic (`:68-69`), without `10#` and with no
bound on the digits:

- The arithmetic wraps at 64 bits, so `--devices 18446744073709551617` counts as 1 and passes, and
  a port beyond 2^64 passes the same way.
- A value with a leading zero reads as octal: `--devices 010` counts as 8, and `--devices 09`
  prints bash's error "value too great for base" and then the message that the value must lie from
  1 to 65000, which 9 does.
- `--seed` passes the pattern alone. The simulator refuses a seed beyond 64 bits only after the
  script started it.

The checks of `LOAD_TEST_RUN_DEADLINE_S` (`:83-87`) and `LOAD_TEST_ENDPOINTS` (`:91-95`) in the
same script already bound the digits and read the value in base 10. The session brings the three
options to the same form:

- **The bound.** Each value is refused with exit 2 before its arithmetic where it holds more
  digits than its range needs, leading zeros aside.
- **The base.** Each value is read in base 10, and the script passes it on in that reading.
- **The seed.** A seed beyond the range the simulator takes, a number of 64 bits, is refused with
  exit 2 before the script starts anything.

The ranges stay as they are: devices from 1 to 65000, a port from 1 to 65535.

## Acceptance criteria

- [ ] Given `--devices 18446744073709551617`, when the load test runs, then it exits 2 and calls
  no API.
- [ ] Given `--snmp-port 18446744073709551617`, when the load test runs, then it exits 2 and
  calls no API.
- [ ] Given `--seed 18446744073709551616`, when the load test runs, then it exits 2 and calls no
  API.
- [ ] Given `--devices 010`, when the load test runs, then it passes, and the scope covers ten
  devices.
- [ ] Given `--devices 09`, when the load test runs, then it passes with nine devices, and its
  error output holds no "value too great for base".
- [ ] Given the cases of the five criteria above against the script as it stands, when the
  self-test runs, then each of them fails: they are seen to fail before the checks change.
- [ ] Given the existing cases of `scripts/test-load-test.sh`, when it runs, then each passes
  unchanged.
- [ ] Given the change, when `git diff --stat <base>` runs, then it lists `scripts/load-test.sh`,
  `scripts/test-load-test.sh`, and the deletion of this file, and nothing else.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `scripts/load-test.sh`, the checks after the options (`:65-69`);
  `scripts/test-load-test.sh`, the cases of the deadline that would wrap (`:201-204`) and of the
  arguments that exit 2 (`:206-210`).
- Read only: the checks of `LOAD_TEST_RUN_DEADLINE_S` and `LOAD_TEST_ENDPOINTS` in
  `scripts/load-test.sh` (`:80-97`); how `crates/simulator/src/main.rs` reads `--seed`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
  The self-test cites NUC-checks-run-by-nuc and is declared in `nuc.toml` (`:133`); a fix of a
  check of the options changes no clause.
- The golden path: the bounded check of `LOAD_TEST_RUN_DEADLINE_S` and its case "a deadline that
  would wrap exits 2".
- The seam: the self-test, which runs the load test on a fixture root with stubs of `scout`,
  `simulator`, `cargo`, and `curl`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The self-test decides criteria 1 to 5 and 7, and its run against the script as it stands
  criterion 6. `git diff --stat` decides criterion 8, and the gate criterion 9.
- The scope is one script and its self-test. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). The community the
  load test hands the simulator is the fake `FAKE_public` and does not change. It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red self-test, a value that wraps or reads as octal and passes, a
  changed range, or a line outside the two scripts. The revert undoes it. The new cases, red
  before and green after, prove it right.
- Stop: the session writes what it found here and hands off where a range would have to change;
  where the simulator or the server would have to change; or where the checks stay red after
  three attempts.
