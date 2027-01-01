# Ticket: The tests pin what the release's decoding accepts and refuses

<!-- Cut from ticket 02 of docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01,
     when the maintainer asked to recut ticket 02 to the limit of NUC-large-work-is-planned §3.
     It carries the spec's *Testing decisions* on the padding test's strict decoding and on the
     new test of a value out of range. The decisions cited by number are the maintainer's answers
     of 2027-01-01, as the spec's header says. -->

## What to build

After the switch, two tests of the reader show what async-snmp 0.20.2 decodes, as the proposed
ADR `API-proto-snmp-on-the-release` says under *Enforcement* and *Consequences*:

- The padding test also decodes its responder's answer with async-snmp's strict decoding
  configuration and sees it fail, so that it cannot pass on an answer that needs no leniency
  (decision 5).
- A new test copies that responder. It answers a Get and a GetBulk with an INTEGER out of its
  range, and the reader sends the list it feeds incomplete, with a failure that names a reason
  (decision 4). The test names whether the library ends such a request as an error or as a
  timeout, which the spec and the ADR leave open.

It lands on its own after ticket 02: until then the padding test still fails on an async-snmp
that drops a padded answer, so Q-3 stays pinned. Tickets 06 and 07 touch different files and
together pass the limit, about 500 lines, so they stay two tickets. The estimate is about 330
changed lines: the strict decoding in `des_padding.rs` about 20, the new test file with its
responder about 230, and the deletion of this file, 80.

## Acceptance criteria

- [ ] Given the answer the padding test's responder gives a DES and a 3DES query, when the test
      decodes it with async-snmp's strict decoding configuration, then the decoding fails, and
      the reader still reads both answers into observations.
- [ ] Given a responder that answers a Get that feeds a list, such as that of the spanning
      tree group, with an INTEGER whose value is out of its range (`02 05 01 00 00 00 00`,
      2^32), and one that answers a GetBulk step of a column with such a value, when the
      reader queries each, then the list it feeds is sent incomplete, with a
      `collect.failure/1` of its step that names a reason, and no observation carries a
      value of that binding. The test names whether the library ended the request as an
      error or as a timeout, and the hand-off says which.
- [ ] Given both tests, when they are read, then each cites `API-proto-snmp-on-the-release` with
      `Verifies:` and the criterion it keeps, Q-3.
- [ ] Given the branch, when `git diff --name-only <base>...HEAD` runs, then it lists only files
      under `crates/adapter-snmp/tests/` and the deletion of this file, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `crates/adapter-snmp/tests/des_padding.rs`, a new test file under
  `crates/adapter-snmp/tests/`. The ADRs that bind them, by `nuc sense binding-adrs --compact`
  with a `--path` for each.
- The spec, *Implementation decisions*, on the decoding of 0.20.2, and *Testing decisions*.
- The ADR `API-proto-snmp-on-the-release`, *Enforcement* and the *Follow-ups* of *Consequences*.
- The golden path: the responder of `crates/adapter-snmp/tests/des_padding.rs`; the reader's
  checks of an incomplete list in `crates/adapter-snmp/tests/spanning_tree.rs`.
- `docs/CONVENTIONS.md` on tests, and the conventions it names for a test's oracle.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/02-the-reader-builds-on-the-async-snmp-release.md

## Mode

unattended, as NUC-large-work-is-planned §10 allows:

- a test decides its criteria: the padding test with its strict decoding and the new test of a
  value out of range, each on the reader after ticket 02;
- its scope is test files alone, under `crates/adapter-snmp/tests/`, and a wrong result costs one
  revert;
- it touches no credential code of the reader and no ADR, so DEV-agent-harness-of-three keeps
  nothing of it with the human, and it counts toward the cap of three like any ticket;
- a wrong test is noticed by the review, which reads the responder's bytes against the test's
  claim, and undone by a revert; the strict decoding that fails, the reader that still reads both
  padded answers, and the incomplete list with its reason prove it right;
- the spec and the ADR accept either outcome, an error or a timeout; the test names which, and the
  maintainer reads it in the hand-off before ticket 05;
- stop: where the strict decoding accepts the padded answer, or where a value out of range gives
  a list that is complete or an observation with a wrong value, the session writes the case into
  this file, commits it on the branch, and hands off, since the premise of decision 4 or of the
  ADR's *Consequences* would then not hold; so too after three attempts at a failing test.
