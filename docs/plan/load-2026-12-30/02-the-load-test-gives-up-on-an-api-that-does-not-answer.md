# Ticket: The load test gives up on an API that does not answer

<!-- Filed on 2026-12-30 from the Q-5 load test of that day, on the maintainer's yes
     (NUC-large-work-is-planned §8). -->

## What to build

`call` of `scripts/load-test.sh` runs `curl` without a time limit. In the load test of
2026-12-30 one `GET /runs/<id>` waited past the run deadline of five hours
(`LOAD_TEST_RUN_DEADLINE_S`) for a server that answered no request; the loop checks that deadline
between calls, so it never fired, and the load test neither failed nor reported.

After this ticket each call of the API gives up after a limit, and a run whose API does not answer
fails the load test at its deadline, with a message that names the call. A call outside the wait
for a run fails the load test at its limit, as a call that did not reach the API does today.

## Acceptance criteria

- [ ] Given `scripts/test-load-test.sh` and a stub of `curl` that gets no answer to a
  `GET /runs/<id>` (it exits 28, as `curl` does at its time limit, where the call sets one,
  and does not return where it sets none), when the load test runs with
  `LOAD_TEST_RUN_DEADLINE_S=1`, then it exits 1, its message names the run and the call that
  got no answer, and the stub's log holds more than one `GET /runs/<id>`. The case asserts
  the exit status, the message, and the log, never a time. A time bound of the self-test only
  ends a case that hangs, as this one does before the fix, where it is seen to fail.
- [ ] Given the header of `scripts/load-test.sh`, when it is read, then it says how long a call
  of the API may take.
- [ ] Given the change, when `scripts/test-load-test.sh`, `nuc check`, and `nuc gate` run, then
  each passes, and every existing case passes unchanged.

## Read first

- Touches: `scripts/load-test.sh`, `scripts/test-load-test.sh`.
- The ADRs that bind each path, by `nuc sense binding-adrs --compact` with a `--path` for each,
  and `--adr <ID>` for each prose ADR that binds the work.
- `docs/CONVENTIONS.md`: 'A test decides by what it sees, never by the clock'; the rules
  `shell/grep-q-pipefail`, `shell/mode`, and `shell/sed-in-place` of `nuc.toml`; the case of
  `STUB_RUNNING` in `scripts/test-load-test.sh` (line 261), which the new case copies.

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- The self-test decides criterion 1, a reading of the header criterion 2, and the self-test,
  `nuc check`, and `nuc gate` criterion 3.
- The scope is `call` and the loop of `run` in one script, its header, and its self-test. A
  wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code (clauses 1 and
  11 of DEV-agent-harness-of-three): `call` passes the token and the fake community on as
  before. One open ticket under the cap of three (clause 9).
- A wrong result shows as a case of the self-test that fails, which `nuc gate` runs. One
  revert undoes it. Criterion 1, seen to fail before the fix, proves it right.
- Stop: the session writes what it found into this ticket and hands off where an existing
  case of the self-test must change, or where the checks stay red after three attempts at one
  cause.
