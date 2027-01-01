# Ticket: The architecture test holds the lock file to the one async-snmp the requirement names

<!-- Cut from ticket 02 of docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01,
     when the maintainer asked to recut ticket 02 to the limit of NUC-large-work-is-planned §3.
     The decisions cited by number are the maintainer's answers of 2027-01-01, as the spec's
     header says. -->

## What to build

After the switch, the architecture test checks the rules of clauses 3 and 4 of the proposed ADR
`API-proto-snmp-on-the-release` that ticket 02 leaves to it, each on the real tree and with a
test that feeds it a violation:

- `Cargo.lock` holds exactly one package async-snmp, from crates.io;
- the exact requirement of the dev-dependency equals the version of that package, and the check
  names no number, so that a raise needs no change of it (decisions 2 and 12);
- no `[patch]` table of the root `Cargo.toml` holds async-snmp under another key with
  `package = "async-snmp"`.

The test may read the lock file itself or the resolve of `cargo metadata`, which reads it.

It lands on its own after ticket 02, which checks the patch under its name and the exact
requirement; until then cargo itself resolves the one requirement of the dev-dependency. Tickets
06 and 07 touch different files and together pass the limit, about 500 lines, so they stay two
tickets. The estimate is about 180 changed lines: the checks about 50, their violation tests
about 60, and the deletion of this file, 68.

## Acceptance criteria

- [ ] Given the workspace, when the architecture test runs, then its checks of the lock file and
      of the patch table pass on the real tree.
- [ ] Given a check of this ticket, when a test hands it a violation, then it fails, each case
      by its own test: a lock file with no async-snmp, one with two, one with an async-snmp from
      a git source, a requirement `=0.20.1` against a lock file at 0.20.2, and a patch entry
      under another key with `package = "async-snmp"`. Each cites `API-proto-snmp-on-the-release`.
- [ ] Given the checks, when `grep -n "0\.20" crates/app/tests/architecture.rs` runs, then it
      prints no line of a check, only lines of the tests' own data.
- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists only
      `crates/app/tests/architecture.rs` and the deletion of this file, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/app/tests/architecture.rs`. The ADRs that bind it, by
  `nuc sense binding-adrs --compact --path crates/app/tests/architecture.rs`.
- The ADR `API-proto-snmp-on-the-release`, clauses 3 and 4 and *Enforcement*.
- The golden path: the checks of the build that ticket 02 leaves in
  `crates/app/tests/architecture.rs`, `snmp_violations` and its violation tests.
- `docs/CONVENTIONS.md` on tests.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/02-the-reader-builds-on-the-async-snmp-release.md

## Mode

unattended, as NUC-large-work-is-planned §10 allows:

- a test decides its criteria: the architecture test on the real tree and its violation tests;
- its scope is one test file, and a wrong result costs one revert;
- it touches no credential code and no ADR, so DEV-agent-harness-of-three keeps nothing of it
  with the human, and it counts toward the cap of three like any ticket;
- a wrong check is noticed by its violation test or by the review, and undone by a revert; the
  passing check on the real tree and each failing violation prove it right;
- stop: where a check fails on the real tree after ticket 02, the lock file holds a second
  async-snmp, or a check needs a number, the session writes the case into this file, commits it
  on the branch, and hands off; so too after three attempts at a failing test.
