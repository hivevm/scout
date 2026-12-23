# Ticket: The keyring closes the gate before it writes

## What to build

A replacement or deletion of a credential leaves no dispatch after its commit that uses the old
credential or the old client. Ticket 10 put a `Gate` before the scan dispatch of the runs: a job
holds its read lock from the moment it opens the credentials of its scope until its dispatch
returns, and the keyring's discard after a committed change takes its write lock. That meets the
duty of ticket 10, but it leaves a window, which the review of ticket 10 named (finding 4):

- Between the commit of a replacement or deletion and the moment the discard holds the write
  lock, a job that read its credentials before the commit may start its dispatch with the deleted
  or replaced credential. For a v2c community, the secret goes over the wire after its deletion
  committed.
- In the same window, a job that takes the read lock after the commit reads the new credentials
  and dispatches on the old client, which still holds the keys of the old credential.

Both end before the discard returns, so before the administrator's request is answered. The
Latitude of SEC-credentials-sealed-in-sqlite allows any way for `app` to learn of a committed
change "as long as no dispatch after the commit uses the old client", and its clause 13 asks the
discard "after the change commits and before the next dispatch". The window breaks both in their
letter.

The keyring closes it by taking the gate's write lock before it writes the change, holding it
across the commit, and discarding before it lets go, so no job opens credentials or dispatches
between the commit and the discard. The maintainer accepted the window for ticket 10 on
2026-12-23 and filed this ticket to close it. The change then waits for the jobs in flight before
it commits, so a request that its client gave up may still commit later.

## Acceptance criteria

- [ ] Given a job that read the credentials of its scope and has not dispatched yet, when an
      administrator deletes one of them, then the job's dispatch either ends before the deletion
      commits, or it does not start with the deleted credential.
- [ ] Given a replacement of a credential that has committed, when a job dispatches next, then
      it dispatches on a client opened after the discard, with the new credential.
- [ ] Given a replacement or deletion while no job runs, when it is answered, then it answers as
      before, and the gate is free again.
- [ ] Given a failure of the store during a replacement or deletion, when it is answered, then the
      gate is free again, and the jobs go on.
- [ ] Given a job in flight that has not yet opened its credentials, when an administrator
      replaces one, then the job ends, and the replacement is answered after it.

## Read first

- Touches: `crates/core-app/src/credential.rs`, `crates/core-app/src/ports.rs`,
  `crates/core-app/src/run.rs`,
  `crates/app/src/lib.rs`, `crates/app/tests/run.rs`
- `ScanDispatch` in `crates/core-app/src/ports.rs`, through which the keyring reaches the gate
  today: it offers no way to close it before a write.
- SEC-credentials-sealed-in-sqlite §13 and its Latitude; the review of ticket 10, finding 4, which
  the hand-off of ticket 10 cites in its *Doubts*.
- `Gate` and `Runner::query` in `crates/core-app/src/run.rs`; `Keyring::replace_credential`,
  `Keyring::delete_credential`, and `Keyring::discard` in `crates/core-app/src/credential.rs`.
- The test `a_replacement_while_a_job_holds_its_credentials_discards_after_the_job` in
  `crates/app/tests/run.rs`, which decides the order of the events.
- Seam: the keyring with a scripted collector behind the gate, as `crates/app/tests/run.rs`
  wires it.

## Blocked by

- docs/plan/snmp-discovery/10-run-end-to-end.md

## Mode

with the human — it changes the keyring, which stores and hands out credentials: code that an
agent must not change unattended (DEV-agent-harness-of-three §11).
