# Ticket: Each field of the recorded bytes holds a value of its own

<!-- Filed on 2027-01-01 by the design revision of the feature spec
     vlans-aggregates-and-spanning-tree (G-11). A check to write: must-fix 2 of round 1 of ticket
     04, the recorded bytes of the spanning tree with the value 3 under both tags 6 and 7, in a
     file that must not change once it merges. The convention "A test tells apart what its rule
     tells apart" stood and did not prevent it. -->

## What to build

Each file under `schema/recorded/` pins the bytes of one version of a kind
([ARC-protobuf-schemas §7](../../adr/ARC-protobuf-schemas.md)). Its test decodes the bytes and
asserts each field. Where two fields of one message hold the same value, the test passes with
the two tags swapped in the schema, and the file cannot be corrected once it has merged.

Ticket 04 of G-11 wrote the root port and its interface as 3 and 3. The review caught it before
the merge. The same pair was equal again in a test of `app`, the contract of `core-app`, the
simulator's test, and, in ticket 06, the fixture of the anonymizer. A check cannot judge every
fixture, but it can judge the recorded bytes, where a mistake is permanent.

After this ticket a test reads every file under `schema/recorded/`, decodes it by its kind, and
fails where two integer fields of one message hold the same value other than 0. A `bool`, a
repeated field, a text, and the value 0, which the encoding leaves out, are not compared. The
review of this revision parsed the 19 files under `schema/recorded/` at 34aa890a, message by
message, and found no such pair.

The estimate is about 250 changed lines, in the test alone: the walk of `schema/recorded/`
and the comparison, about 60; the integer fields of each of the 17 kinds, read from its
generated type, about 120; the cases of criteria 2 and 3 and the doc comment, about 70.

## Acceptance criteria

- [ ] Given every file under `schema/recorded/` on `main`, when the new test runs, then it
  passes, or the stop below applies.
- [ ] Given a copy of `scout.inventory.spanning_tree.v1.hex` in a temporary directory with the
  root port's value written under the root interface's tag too, when the test reads that
  directory, then it fails and names the file and both fields.
- [ ] Given a file under `schema/recorded/` of a kind the test cannot decode, when it runs, then
  it fails and names the file, so that a new kind cannot pass unread.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `crates/core-model/tests/` (a new test, or a test beside the recorded bytes' test in
  `crates/core-model/tests/schema.rs`).
- The ADRs that bind the path, by `nuc sense binding-adrs --compact --path crates/core-model/tests`;
  ARC-protobuf-schemas §7.
- `docs/CONVENTIONS.md`: "A test tells apart what its rule tells apart" and "A test builds its
  payloads from the generated types".
- The golden path: the tests `recorded_*_still_decodes` of `crates/core-model/tests/schema.rs`.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- a test decides each criterion, and the change adds a test alone;
- a wrong result costs one revert;
- it touches no credential code and no path the harness ADR keeps with the human;
- the mutated copy of criterion 2 proves it right;
- stop: where a file on `main` already holds two equal values, the session must not edit it, as
  ARC-protobuf-schemas §7 forbids. It writes the file and the fields into this file and hands
  off, so that the maintainer decides between a listed exception and a new version of the kind.
