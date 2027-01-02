# Ticket: The architecture test holds NOTICE to the pin of proto-snmp

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, a check to
     write (the quality bar of AGENTS.md: a mistake that a check would have caught becomes a
     check). Evidence: round 1 of the review of ticket 02 of that spec found `NOTICE` naming
     async-snmp, which API-proto-snmp-on-the-release §6 forbids, as its one must-fix finding; the
     fix took a commit and a second round. The ADR lists that property under *Not mechanically
     decidable*, "Review reads it", though a test reads it from one file. -->

## What to build

The architecture test checks two properties of `NOTICE` that API-proto-snmp-on-the-release
leaves to review, and that a test can read from the real files:

- `NOTICE` names no async-snmp (clause 6);
- the commit that `NOTICE` names for `proto-snmp` is the `rev` of the dependency of
  `adapter-snmp` on `proto-snmp` (clauses 6 and 7), so a raise that moves the pin alone fails.

Each property has a check on the real files and a test that feeds the check a violation, as the
other rules of that ADR have in the same test. The ADR's text stays as it is, by
NUC-decisions-are-proposed-then-accepted §6; the test cites it. About 80 changed lines.

## Acceptance criteria

- [ ] Given the real `NOTICE` and the real manifests, when the architecture test runs, then the
      check of `NOTICE` reports no violation.
- [ ] Given a `NOTICE` that names async-snmp, when the check runs, then it reports that `NOTICE`
      names async-snmp.
- [ ] Given a `NOTICE` whose commit for `proto-snmp` differs from the `rev` of `adapter-snmp`, or
      that names no commit, when the check runs, then it reports both commits, or the missing one.
- [ ] Given each new test, then it cites `Verifies: API-proto-snmp-on-the-release`, and the
      hand-off shows each violation test seen to fail with its rule taken out of the check.
- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists
      `crates/app/tests/architecture.rs`, the deletion of this file, and at most a backlog entry
      in a commit of its own (NUC-large-work-is-planned §6 and §7), and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/app/tests/architecture.rs`; reads `NOTICE` and
  `crates/adapter-snmp/Cargo.toml`.
- API-proto-snmp-on-the-release, *Decision* clauses 6 and 7 and *Enforcement*.
- The golden path: `snmp_violations` and `lock_violations` in `crates/app/tests/architecture.rs`,
  with their violation tests, and `imedge_rev`, which reads the `rev` of the dependency.
- `docs/CONVENTIONS.md`, "A test's oracle is its own": the violation tests write their `NOTICE`
  text as literals of their own.

## Blocked by

- docs/plan/revision-2027-01-02/02-the-lock-file-test-drops-its-assertion-that-the-file-was-read.md

## Mode

unattended, under [NUC-large-work-is-planned §10](../../adr/NUC-large-work-is-planned.md):

- a test decides each criterion;
- the change touches one test file and no code of the crates, so a wrong result costs one revert;
- it touches no credential code, which DEV-agent-harness-of-three keeps with the human;
- it is one open ticket under the cap of three of DEV-agent-harness-of-three §9, worked after
  ticket 02 of this directory, so the two never change `architecture.rs` at once;
- a wrong check shows as a failure of the real-tree test, or as a violation test that passes
  with its rule taken out, which the hand-off shows;
- stop: where the real `NOTICE` fails the check, the session hands off with the failure and
  changes no `NOTICE`, since that is a change of the notice the maintainer reads.
