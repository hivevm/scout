# Ticket: The load test times the requests of the bridge tables against Q-5

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. Point 10 of the
     maintainer's answers of 2026-12-30: one load test over the existing generated network, after
     the tickets. Every value here is a documentation value. -->

## What to build

Each queried device now costs requests more: one each for the static VLAN table, the spanning
tree port table, and the aggregate port table on a device without them, and more on a bridge
(API-bridge-and-resolution-entries, *Consequences*). The load test runs once over the existing
generated network of 50,000 devices, which serves none of the new tables, and its report is held
against Q-5: a full run within four hours.

- The session runs `LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh --devices 50000`, the setting of the
  last run of 50,000 devices, on the maintainer's instruction, on a machine where no other load test
  runs.
- The hand-off gives the report: per run the duration, the devices per second, the prune and the
  derivation after it, and the observations stored by kind, the four new kinds among them.
- The hand-off compares the duration with the last report of the load test, and says whether Q-5
  holds.
- Where Q-5 does not hold, the session records a backlog entry with the report, and changes no
  reading.

## Acceptance criteria

- [ ] Given a run of `scripts/load-test.sh --devices 50 --work <dir>` without `LOAD_TEST_ENDPOINTS`
      first, when it completes, then `census-1.txt` of its work directory counts 50 observations of
      each of the four new kinds, one empty complete list per device.
- [ ] Given the run of 50,000 devices, when it completes, then the hand-off shows its report, the
      first run's duration against four hours, and the growth from the last report.
- [ ] Given the change, no tracked file changes but a backlog entry where Q-5 does not hold, and
      `nuc gate` passes.

## Read first

- Touches: nothing tracked, but a backlog entry under `docs/backlog/` where Q-5 does not hold.
- Q-5 of `docs/SPECIFICATION.md`.
- The header of `scripts/load-test.sh`.
- The report of the last run of 50,000 devices with the same `LOAD_TEST_ENDPOINTS`, as the
  maintainer hands it.
- `docs/adr/API-bridge-and-resolution-entries.md`, *Consequences*, its first negative bullet.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/03-an-aggregate-is-listed-with-its-ports.md
- docs/plan/vlans-aggregates-and-spanning-tree/04-the-spanning-tree-is-listed.md

## Mode

with the human. The load test runs on a human's instruction, as its header says, since one run of
50,000 devices builds in release and holds the machine for hours. The maintainer chooses when it
runs. Stop: the session hands off where the run fails for another cause than the new tables, or
where it has not completed within eight hours.
