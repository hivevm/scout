# Ticket: Three struct-field deletions survive the tests

<!-- Filed on 2026-12-28 from the backlog entry three-struct-field-deletions-survive-the-tests, by
     the maintainer's triage of that day (point 8, a quick win), without a spec. The review of
     ticket 02 of revision-2026-12-28 found them. The line numbers stand here as on c6b5a26. -->

## What to build

The runs of cargo-mutants 27.1.0 for ticket 02 of revision-2026-12-28 also made the struct-field
deletions of each file. Three survived at e997d4a, and the run was not repeated
since: with the field's line deleted by hand, `cargo test --workspace` stayed green.

- **`subjects` in `Rules::new_group`** (`crates/mod-inventory/src/identity.rs:295`). A new group
  starts with the subject of its first sighting. Without it, the group starts with none, and
  `join` (`:306-327`) reads `subjects` to decide whether a sighting's subject is new to the group
  and records a merge then.
- **`last_ms` in `read`** (`crates/mod-inventory/src/sighting.rs:238`). A new sighting starts with
  the time of its first observation. Without it, the field starts at its default, and the line
  after (`:242`) raises it to the maximum of the two.
- **`payload` in `store`** (`crates/adapter-sqlite/src/lib.rs:523`). The envelope is stored
  without its payload (`:70`, `:79-82`). Without the field, the envelope holds the payload too, and
  the reading (`:454-456`) sets the payload from its own column, so what a query gives is the same.

Whether each is an equivalent mutant was not judged. For each, the session writes a test that
tells the field apart, or, where no input can, names it equivalent, as `docs/CONVENTIONS.md`
(`:42-48`) asks of a survivor: a sentence that names the input that cannot tell it apart, in a
comment at the field, so that the next run of the sensor that reaches the file is read against
it.

The code under test does not change. A field shown equivalent is not removed here.

## Acceptance criteria

- [ ] Given each of the three fields, when its line is deleted by hand and `cargo test --workspace`
  runs, then a test fails, or the code carries at the field a comment that names it equivalent and
  the input that cannot tell it apart.
- [ ] Given each new test, when it runs against the code with its field deleted, then it fails:
  it is seen to fail before it is kept, and the deletion is reverted.
- [ ] Given each field named equivalent, when the review reads its comment, then the comment names
  an input, and no test of the suite can be written that fails on the deletion: the review checks
  the claim, since two survivors called equivalent were not (`docs/CONVENTIONS.md`, tickets 07 and
  09 of endpoints-from-mac-and-arp-tables).
- [ ] Given the change, when `git diff <base> -- crates/mod-inventory/src crates/adapter-sqlite/src`
  runs, then it shows comments alone, or nothing.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: the tests of `crates/mod-inventory/tests/` that read groups and sightings, among them
  `identity.rs`; the tests of `crates/adapter-sqlite/tests/sqlite.rs`; comments at the three fields
  in `crates/mod-inventory/src/identity.rs`, `crates/mod-inventory/src/sighting.rs`, and
  `crates/adapter-sqlite/src/lib.rs`, where a field is named equivalent.
- Read only: `join` and `held` in `crates/mod-inventory/src/identity.rs`; `read` in
  `crates/mod-inventory/src/sighting.rs`; the table `observations`, `store`, and `observations` in
  `crates/adapter-sqlite/src/lib.rs`; `.cargo/mutants.toml`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each;
  OPS-mutants-as-declared-sensor for the sensor.
- `docs/CONVENTIONS.md`, *A test tells apart what its rule tells apart*.
- The golden path: the comment at `crates/simulator/src/recording.rs:871`, which names a mutant
  no input can decide, for the form of a sentence at the code.
- The seam: the public functions of `mod-inventory` that its tests call, and the
  `SqliteRepository` through its tests; a deletion made by hand decides each field.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The test suite with each deletion made by hand and reverted decides criteria 1 and 2. The
  review decides criterion 3, `git diff` criterion 4, and the gate criterion 5.
- The scope is tests, and comments at three fields. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer: no ADR and no
  `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1), and no code that stores, encrypts,
  decrypts, assigns, or hands out credentials (DEV-agent-harness-of-three §11). It counts as one
  ticket under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a red suite, a new test that passes with its field deleted, a field
  called equivalent for which a failing test exists, or a change of code beyond comments. The
  revert undoes it. Each deletion, failing a test or named equivalent by its input, proves it
  right.
- Stop: the session writes what it found here and hands off where a deletion shows a defect, a
  behaviour the rules call wrong, since that is a finding for the backlog; where the code under
  test would have to change; or where the checks stay red after three attempts.
