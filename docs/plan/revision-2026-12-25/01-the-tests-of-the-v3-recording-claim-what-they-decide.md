# Ticket: The tests of the v3 recording claim what they decide

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery.
     Evidence: three lesser findings of the review of ticket 13 of snmp-discovery (#76) that the
     branch neither fixed nor named in the doubts of its hand-off, which read "Unsure: none"
     ([`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done): a lesser finding is
     fixed or named in the doubts). -->

## What to build

The tests that run the recorded cases over the recording of the Zyxel GS1915-26HPv2 by SNMPv3
must say what they decide, and decide what they say:

- `r1_the_device_recorded_by_v3_is_the_same_and_named_by_vendor_and_model` in
  `crates/mod-inventory/tests/identity.rs` and its doc comment say "the same device". Anonymized
  data cannot show that two recordings come from one device; the test shows the same R1 result.
  Its name and comment say that.
- The same test asserts that no `0.0.0.0` stands among the device's addresses. The recording holds
  no such observation, so the assertion decides nothing about `mod-inventory`. The tests of
  `adapter-snmp` decide it where the address is read
  (`an_unspecified_or_loopback_address_an_agent_lists_is_no_address_of_the_device` and its
  neighbours in `crates/adapter-snmp/tests/inventory.rs`). The assertion goes, with that reason in
  the hand-off's *Tests changed*.
- `the_recording_keeps_what_the_rules_of_the_device_read` in
  `crates/simulator/tests/recording.rs` prints the file name with `eprintln!` so that a failure
  names its recording. The helper's assertions name the file in their messages instead, and the
  print goes.

## Acceptance criteria

- [ ] Given the tree after the change, when `crates/*/tests/` is searched for `eprintln!`,
      `println!`, and `dbg!`, then none is found.
- [ ] Given a copy of the v3 recording with one value the helper of `recording.rs` asserts
      changed, when `the_recording_keeps_what_the_rules_of_the_device_read` runs, then it fails
      with a message that names `zyxel-gs1915-26hpv2.v3.hex`; the hand-off shows the message.
- [ ] Given the tree after the change, when `git grep -n -e "is_the_same" -e "the same
      device\b" -e "0\.0\.0\.0" -- crates/mod-inventory/tests/identity.rs` runs, then it
      finds nothing, and the R1 test of the v3 recording still asserts the vendor and the
      model.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes, and every other
      assertion of the recorded cases stands unchanged.

## Read first

- Touches: `crates/mod-inventory/tests/identity.rs` (the R1 tests of the recordings, near the
  helper `recorded_device_is_known_by_its_engine_id`), `crates/simulator/tests/recording.rs`.
- `docs/CONVENTIONS.md`, the entries on payloads from the generated types and on recordings
  written by `simulator record`: no recording changes here.
- The specification's *Provenance* constraint: no value of a real device enters a test, a
  message, or the hand-off.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The search decides criterion 1, the failing copy criterion 2, the search criterion 3, and the
  checks criterion 4.
- The scope is two test files; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work. It counts as
  one ticket under the cap of three.
- A wrong result shows as a weakened assertion, which the tests-kept sensor and the review see;
  the revert undoes it. The message of criterion 2 proves the file is named.
- Stop: the session writes what it found here and hands off in any of these cases:
  - a recording would have to change;
  - an assertion other than the one on `0.0.0.0` would have to go;
  - the v3 recording does hold `0.0.0.0` among the addresses the agent lists, so that the
    assertion decides what `adapter-snmp` leaves out of a real answer;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
