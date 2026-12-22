# Ticket: Load test — 50,000 simulated devices within four hours

## What to build

A simulator binary of the workspace answers SNMP for many devices with recorded and generated
data, LLDP neighbours included. A load test runs one full run over 50,000 simulated devices
against the SQLite repository and reports the duration, the write rate, and the size of the
database. It runs by hand or on a schedule, not before every push.

## Acceptance criteria

- [ ] Given 50,000 simulated devices, when one run covers them, then it completes within four
      hours, about 3.5 devices per second.
- [ ] The report names the duration, the devices per second, the observations stored, and the
      size of the database.
- [ ] Given a second run without changes, then the database grows by no stored observation but
      the run records.
- [ ] If the first criterion fails, the session writes the measurements here and stops; a
      PostgreSQL adapter is then its own work, decided by the maintainer.

## Read first

- Touches: `crates/simulator/`, `crates/app/`, `scripts/`, `.github/workflows/`
- Specification Q-5; OPS-dev-container clause 7 (the simulator is a binary, not a container).
- The spec's section *Storage*.
- Seam: the wired binary against the simulator.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

with the human — its result decides whether SQLite holds or a PostgreSQL adapter follows, which
is the maintainer's call.
