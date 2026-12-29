# Ticket: The recording by v2c pins its vendor and model

<!-- Filed on 2026-12-29 by the second design revision of the day, of the feature spec
     endpoints-from-mac-and-arp-tables. A review finding of the work in scope: the review of
     ticket 11 of that spec left it to this revision. -->

## What to build

Since ticket 11 of endpoints-from-mac-and-arp-tables, both recordings of the Zyxel GS1915-26HPv2
under `crates/simulator/recorded/` name the switch's vendor and model in their system. The tests
of rule R1 in `crates/mod-inventory/tests/identity.rs` still read as if the recording by v2c did
not:

- `r1_the_recording_by_v3_gives_the_result_of_v2c_with_vendor_and_model` is the only test that
  asserts the vendor `Zyxel` and the model `GS1915-26HPv2`, and only for the recording by v3. Its
  doc says the vendor and model are what v3 adds to the result of v2c.
- No test pins the vendor and the model the recording by v2c gives. The review of ticket 11
  (lesser finding 2) found it, and the maintainer's instruction for that ticket allowed no further
  change of these tests there.

After this ticket the shared helper `recorded_device_is_known_by_its_engine_id` asserts the
vendor and the model for both recordings. The test of v3 stays, as the run of the helper on the
second recording, under the name `r1_the_recording_by_v3_gives_the_result_of_v2c`, and its doc
says that. No test is removed, and no other assertion changes.

## Acceptance criteria

- [ ] Given the recording by v2c, when
  `r1_the_recorded_device_without_components_is_known_by_its_engine_id` runs, then it asserts the
  vendor `Zyxel` and the model `GS1915-26HPv2`, and it is seen to fail with either expected value
  changed.
- [ ] Given `crates/mod-inventory/tests/identity.rs`, when `git grep -n -i
  'with_vendor_and_model\|names no vendor'` reads it, then it finds nothing, and the doc of the
  test of v3 names no value that the recording by v2c lacks.
- [ ] Given the change, when `git diff` of the test file against the base is read, then it
  removes no `#[test]` and no `Verifies:` marker, and the only assertions it moves are the two of
  the vendor and the model, from the test of v3 into the helper. The tests-kept sensor does not
  decide this: it names deleted files, not removed tests.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: `crates/mod-inventory/tests/identity.rs`.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path
  crates/mod-inventory/tests/identity.rs`.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated" and "A test of a recording pins
  what its rule decides, not what the file happens to hold".
- The entry of `simulator` in `docs/ARCHITECTURE.md`, on what the recordings hold.

## Blocked by

None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- A test decides criteria 1 and 4, and `git grep` and the diff of one file decide 2 and 3.
- The scope is one test file, so a wrong result costs one revert.
- It touches no credential code and nothing else DEV-agent-harness-of-three keeps with the human,
  and it is one ticket under the cap of three.
- A wrong result is noticed by a red test of `identity.rs`. The test of criterion 1, seen to fail
  with either expected value changed, proves it right.
- The stop: where a recording has to change, where a test would have to go, or where an
  assertion other than those named above would have to change, the session leaves its state in
  this ticket and hands off.
