# Ticket: The rest of the first run grows linearly

<!-- Filed on 2026-12-30 from the backlog entries "The first run of the load test still grows
     faster than linearly" and "The topology scans every link for each placed link", on the
     maintainer's yes (NUC-large-work-is-planned §8). -->

## What to build

Ticket 01 of this directory made the identity rules of the inventory linear. Run 1 of the load
test with `LOAD_TEST_ENDPOINTS=10` still grows faster than linearly:

| devices | run 1 | run 2 | run 1 - run 2 | `identity::assign` |
|---|---|---|---|---|
| 5,000 | 177.9 s | 147.5 s | 30.4 s | 0.118 s |
| 10,000 | 420.9 s | 281.8 s | 139.1 s | 0.408 s |

Run 2 stores nothing new and derives nothing, so the part of run 1 beyond run 2 holds the derivation
and the storing of new observations; it grew x4.6 for twice the devices. Run 1 grew x2.37; an
extrapolation of run 1 to 50,000 devices from these two points is not reliable. The search before
ticket 01 measured the topology's `Built::add_placed` and `finish` at x10.6 and `moves::record` at
x4.1 per doubling, but nobody measured them after it. Two scans of every link are named in the code:
`Built::add_placed` looks through all links for one between the switch and the far device, and
`listed` of the moves looks through all links for the one whose evidence is the forwarding entries
of a placed endpoint. Both scan once for each link or endpoint that the forwarding tables place, so
their cost grows with the square of the devices. A fix looks the links up by an index, by the
devices of their ends and by their evidence.

After this ticket each step of run 1 grows about linearly with the devices, and the hand-off names
the steps that did not, with their evidence before and after.

## Acceptance criteria

- [ ] Given the server on the code of `main`, when the first runs of
  `LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh --devices 5000` and `--devices 10000` are measured
  step by step (by timings the session adds for the measure and removes before the hand-off),
  then the hand-off names each step of run 1 that takes at least 2 s at 10,000 devices and whose
  time grows more than 2.5 times between the two sizes, with its timings at both. A step is a
  function the derivation of run 1 or the storing of its observations calls once per wave or per
  batch. The hand-off lists a step below 2 s that grows more than 2.5 times with its timings, and
  it gets no test and no fix.
- [ ] Given a test at the seam of each step so named, with a count the test sees (links or
  endpoints examined, or reads of a fake store), never the clock, when the devices double, then
  the count grows at most 2.5 times; each such test is seen to fail before its fix.
- [ ] Given the fix, when `LOAD_TEST_ENDPOINTS=10 scripts/load-test.sh --devices 5000` and
  `--devices 10000` run with the timings of criterion 1 still in place, then each step that
  criterion 1 named takes at 10,000 at most 2.5 times its time at 5,000, and run 1 of 10,000 at
  most 2.2 times run 1 of 5,000; the hand-off shows both reports, the timings of each named step
  before and after, and run 1 - run 2 at both sizes. The two runs follow each other, with no
  other load test and no build on the machine.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, and every existing
  test passes unchanged; the counts "devices listed" and "links listed" of the load test's
  reports are the same as before the fix at both sizes (55,000 and 60,000 at 5,000 devices,
  110,000 and 120,000 at 10,000). The existing tests of `crates/mod-topology/tests/moves.rs`
  hold the moves, since the load test lists none.

## Read first

- Touches: found by the measure; expected in `crates/mod-topology/src/lib.rs`
  (`Built::add_placed`, `finish`), `crates/mod-topology/src/moves.rs` (`listed`, `record`), and
  `crates/core-app/src/derive.rs` (`stamp`, see
  `docs/backlog/stamp-scans-every-earlier-location-for-each-location.md`; the branch deletes that
  entry only where it fixes `stamp`). The ADRs that bind
  each path, by `nuc sense binding-adrs --compact` with a `--path` for each, and `--adr <ID>`
  for each prose ADR that binds the work.
- The glossary: *Link* (with the link of forwarding entries it defines), *Location*, *Move*,
  *Endpoint*, *Run*. The seam: the topology through its deriver from generated observations
  (`crates/mod-topology/tests/`), or the seam of the step the measure finds.
- `docs/CONVENTIONS.md`: "A test decides by what it sees, never by the clock".
- Q-5 of `docs/SPECIFICATION.md`; the header of `scripts/load-test.sh`.
- The hand-off of ticket 01 (commit `fd531296`, merged by pull request #173), for the measures
  and the shape of its count test.
- `docs/backlog/derivation-after-of-the-load-test-does-not-hold-the-derivation-of-run-1.md`: the
  derivation of run 1 lies inside "duration", and the line "derivation after" does not show it.

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests with a count decide criterion 2, and `nuc check` and `nuc gate` criterion 4.
  Criteria 1 and 3 are measures of the load test, which no test decides: the hand-off shows
  their reports, and the maintainer reads them before the merge. The maintainer's yes to this
  ticket is the instruction the header of `scripts/load-test.sh` asks for, for runs of at most
  10,000 devices, one at a time on the machine.
- The scope is the steps the measure names and their tests. A wrong result costs one revert.
- It changes no ADR, not the specification, and not the schema of the store, and touches no
  credential code and nothing under `crates/adapter-sqlite/src/`, which holds the credential store
  (clauses 1 and 11 of DEV-agent-harness-of-three, and the maintainer's bound for this ticket).
  One open ticket under the cap of three (clause 9).
- A wrong result shows as an existing test that fails, as a count of devices or links listed that
  differs from the one before the fix, or as a step or a run 1 beyond the bounds of criterion 3.
  One revert undoes it. Criterion 2, seen to fail before each fix, and the reports of criterion 3
  prove it right.
- Stop: the session writes what it found into this ticket and hands off where a fix would change
  what an accepted ADR decides, the schema of the store, code under `crates/adapter-sqlite/src/`, or
  a result any existing test holds; where the measure names no step; where a run of the load test
  has not reported within one hour, which the session bounds by `LOAD_TEST_RUN_DEADLINE_S=3600`;
  where a step grows faster than linearly but its fix does not fit the session beside the others,
  which then goes to the backlog
  ([NUC-large-work-is-planned §6](../../adr/NUC-large-work-is-planned.md)); where criterion 3
  does not hold after the fix; or where the checks stay red after three attempts at one cause.
