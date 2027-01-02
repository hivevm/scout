# Ticket: The lock-file test drops its assertion that the file was read

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, a check to
     drop (the quality bar of AGENTS.md; NUC-design-is-revised §7). Evidence: the review of
     ticket 07 of that spec (finding 3) read the assertion as adding nothing; the hand-off of
     ticket 07 kept it by the maintainer's answer and named it under *Unsure*. It prevented
     nothing since. Only the maintainer decides a drop (NUC-design-is-revised §7). The maintainer
     kept the assertion on 2027-01-01 (the hand-off of ticket 07, 8f010a2f) and said yes to its
     drop on 2027-01-02, answering round 1 of the review of this revision. -->

## What to build

`the_lock_file_holds_the_one_async_snmp_of_the_requirement` in
`crates/app/tests/architecture.rs` asserts that the lock file it read names async-snmp before it
runs `lock_violations` on it. That assertion decides nothing the lines around it do not: a lock
file that cannot be read fails the test at its read, and one that holds no async-snmp gives the
violation "Cargo.lock holds 0 packages async-snmp, not one", on which the test fails. The
assertion goes; the test keeps its check of the real tree. About 5 changed lines.

The assertion of the same form in
`the_workspace_keeps_http_and_tls_in_the_rest_adapter_and_aws_lc_out` stays: `rest_violations`
reports nothing on a lock file it could not read, so there the assertion decides.

## Acceptance criteria

- [ ] Given the real tree, when `cargo test -p app --test architecture` runs, then the test
      passes without the assertion.
- [ ] Given `lock_violations` fed a lock file without async-snmp, when the test
      `a_lock_file_with_no_async_snmp_fails` runs, then it passes, unchanged; the hand-off names
      it as what still decides the case the assertion held.
- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists
      `crates/app/tests/architecture.rs`, the deletion of this file, and at most a backlog entry
      in a commit of its own (NUC-large-work-is-planned §6 and §7), the hand-off names the changed
      test with its reason under *Tests changed*, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/app/tests/architecture.rs`.
- API-proto-snmp-on-the-release, *Enforcement*.
- The hand-off of ticket 07 of proto-snmp-on-the-async-snmp-release, commit 8f010a2f, *Doubts*,
  second point.

## Blocked by

- None (can start immediately)

## Mode

unattended, under [NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md):

- a test decides each criterion;
- the change removes one assertion of one test, so a wrong result costs one revert;
- it touches no credential code, and the maintainer said yes to the drop on 2027-01-02, so
  nothing in it waits for the human;
- it is one open ticket under the cap of three of DEV-agent-harness-of-three §9, and ticket 01
  of this directory, which changes the same test file, waits for it;
- the violation test of an empty lock file proves the case still fails;
- stop: where the assertion turns out to decide a case no other test does, the session hands off
  with that case and keeps it.
