# Ticket: The load test holds Q-5 after the switch

<!-- Cut from docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01, from decision 10
     of the maintainer's answers of 2027-01-01: passing means Q-5 holds, and more than 25 % slower
     than the 2,022.1 s of 2026-12-31 becomes a backlog entry, not a block. -->

## What to build

The load test of Q-5 runs on the tree of `main` after ticket 02, with the setting of ticket 08 of
vlans-aggregates-and-spanning-tree, and its result is reported against that run: run 1 took
2,022.1 s on `main` at 637bc512, over 3,250,000 observations. The simulated devices speak v2c, so
the test measures the reader's throughput on the new library, not its v3 path.

- Before it starts, the session checks the free disk and the limit of open files the script
  needs; the run of 2026-12-31 held one database of 50,000 devices.
- The test runs in the foreground of a session the maintainer started, on the maintainer's
  instruction, since it takes about an hour of the machine.
- Where run 1 takes more than 2,527.6 s, 25 % above 2,022.1 s, the session records a backlog
  entry with both durations and the commits; it does not look for the cause here.
- The entry of `simulator` in `docs/ARCHITECTURE.md` names the last run of the load test; it
  names the new one, its duration, its commit, and that the reader built on async-snmp 0.20.2.

## Acceptance criteria

- [ ] Given the tree of `main` after ticket 02, when
      `LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh --devices 50000` runs, then it exits 0 and
      its report gives run 1 at most 14,400 s, and the hand-off quotes the report's lines of
      duration, devices per second, prunes, and observations for both runs.
- [ ] Given the report, when run 1 is above 2,527.6 s, then a backlog entry names both durations,
      both commits, and the observations stored; at or below it, the hand-off says so and no
      entry is written.
- [ ] Given the branch, when `git diff --stat <base>...HEAD` runs, then it lists only the deletion
      of this file, `docs/ARCHITECTURE.md`, and any backlog entry; the entry of `simulator` names
      the new run by its duration and commit; and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/ARCHITECTURE.md` (the entry of `simulator`), `docs/backlog/` (only where run 1
  is slower by more than 25 %).
- The header of `scripts/load-test.sh`, for its setting, its limits, and its report.
- The backlog entry
  `the-prune-after-run-2-of-the-load-test-took-fourteen-times-that-after-run-1.md`, for the runs
  of 2026-12-30 and 2026-12-31 and how far they scatter.
- The golden path: ticket 08 of vlans-aggregates-and-spanning-tree, as commit 05feb7dc deleted
  it, its hand-off cb106a9e, and the overview's line of that run, a037cfdd.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/02-the-reader-builds-on-the-async-snmp-release.md

## Mode

with the human. The load test runs on a human's instruction, not in the gate, as the header of
`scripts/load-test.sh` says, and it holds the machine for about an hour. Stop: where the script
fails before run 1 ends, or the disk cannot hold the run, the session reports the failure
unfiltered and hands off without a retry, since a retry is the maintainer's call.
