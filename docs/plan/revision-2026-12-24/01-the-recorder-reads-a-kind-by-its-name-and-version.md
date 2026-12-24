# Ticket: The recorder reads a kind by its name and its version

<!-- Filed by the design revision of 2026-12-24. Evidence: the module `recording` of
     `crates/simulator/` reads the kind of an observation by its name alone, in 22 comparisons
     across four functions, counted on 2026-12-24: two `match` chains of guards
     `k if k == kinds::X.0`, one `k.name == kinds::NEIGHBOR.0`, and one chain of
     `if kind == kinds::X.0` and `kind != kinds::X.0`. The test of API-lists-in-force-by-order §9
     that ticket 01 of revision-2026-12-23c wrote to "catch the next copy" (#41) finds none of
     them, because it looks only for a name and a version compared together. Offends
     ARC-protobuf-schemas (a breaking change gets a new version) and API-lists-in-force-by-order §9
     (the kind is read once, by `Observation::is`). -->

## What to build

`simulator record` anonymizes the observations of a real device kind by kind. Today it picks the
kind by its name alone, so an observation of a later version of a known kind, such as a
`topology.neighbor/2`, would be decoded and made up as if it were version 1. The recorder must
read each kind by its name and its version, through the one reading of `core-model`, and refuse
a kind whose version it does not know, as it refuses a kind it does not know. The test that holds
the one reading must find a kind compared by its name alone against a constant of
`core_model::kinds`.

## Acceptance criteria

- [ ] Given an observation of `topology.neighbor` at a version the recorder does not know, when
      `anonymize` reads it, then it fails and names the kind with its version, and writes no
      recording.
- [ ] Given the same for each other kind the recorder makes up (`discovery.reachable`,
      `inventory.system`, `inventory.component`, `inventory.interface`, `net.address`,
      `collect.failure`), when `anonymize` reads it, then it fails the same way.
- [ ] Given the recording `crates/simulator/recorded/zyxel-gs1915-26hpv2.v2c.hex`, when the tests
      of `crates/simulator/tests/recording.rs` and the recorded cases of `mod-inventory` and
      `mod-topology` run, then they pass unchanged.
- [ ] Given a source under `crates/*/src` that compares a kind's name with `kinds::<KIND>.0`
      (by `==`, by `!=`, or as a `match` guard) and no version, when
      `crates/app/tests/kind_reading.rs` runs, then it fails and names the file. This covers each
      form `recording.rs` holds today: the guard `k if k == kinds::X.0`, the field
      `k.name == kinds::X.0`, and the bare `kind == kinds::X.0` and `kind != kinds::X.0` of an
      `if` chain. A case of the test puts a copy of each form into a source and sees it found.
- [ ] Given the tree after the change, when `crates/app/tests/kind_reading.rs` runs, then it
      passes: no file but `core-model/src/lists.rs` reads a kind by hand.

## Read first

- Touches: `crates/simulator/src/recording.rs`, `crates/simulator/tests/recording.rs`,
  `crates/app/tests/kind_reading.rs`
- API-lists-in-force-by-order §9, ARC-protobuf-schemas.
- `docs/CONVENTIONS.md`, "A test builds its payloads from the generated types" and "A rule
  changes everywhere it is stated": the header of `recording.rs` states what it refuses.
- The golden path it copies: `Observation::is` in `crates/core-model/src/lists.rs`, and the cases
  of `kind_reading.rs` that put a copy into a source.
- The recording holds anonymized data of the maintainer's device. The session quotes no value of
  it in a commit, a test, or a hand-off.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- Each criterion is decided by a test, as listed.
- The scope is two files of the simulator and one test of `app`; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work: the
  recorder stores, encrypts, and hands out no credential. It counts as one ticket under the cap
  of three.
- A wrong result shows as a failing recorded case or a recording that no longer round-trips; the
  revert undoes it. The tests of criteria 1, 2, and 4, each seen to fail before the change, prove
  it right.
- Stop: where the recording itself would have to change, or where `scripts/check-all.sh` is still
  red after three attempts at one cause, the session writes what it found here and hands off.
