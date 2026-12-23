# Ticket: The BER decoding of an SNMP answer has a fuzz target

<!-- Filed by the design revision of 2026-12-23 (3), from the backlog entry "The BER decoding of an
     answer has no fuzz target", which this ticket's commit deletes. A parser of device data
     without a fuzz test, against Q-8 and OPS-rust-toolchain-with-fuzzing clause 10. Evidence: the
     survey of this revision found that the six targets of `crates/fuzz` feed values, never
     bytes. The maintainer chose on 2026-12-23 to make a ticket of it alone. -->

## What to build

Q-8 names every parser of data from a device. The first one an SNMP answer meets is the BER
decoding of async-snmp, in IMEdge's copy. The six targets of `crates/fuzz` reach only what
`adapter-snmp` owns: they feed the decoding of the values of an answer into observations with
values a script makes up, never with the bytes of an answer.

async-snmp 0.18.1 offers a decoding from bytes: `Message::decode` of a community message and its
v3 counterpart. `adapter-snmp` cannot call it in a fuzz build:

- API-snmp-through-proto-snmp clause 1 keeps async-snmp out of `crates/fuzz`, in any kind;
- clause 4 of that ADR allows async-snmp in `adapter-snmp` only as a dev-dependency, while a fuzz
  target builds against the normal dependencies;
- `proto-snmp` exposes no decoding from bytes, and its `testing` module translates only an
  async-snmp value.

A target therefore needs one of two ways, and the maintainer chooses it:

- `proto-snmp` exposes a decoding of an answer from bytes into its own words, at a raised rev of
  IMEdge, and the seam `adapter_snmp::fuzzing` feeds it to a target of its own;
- an ADR that supersedes API-snmp-through-proto-snmp allows async-snmp as a normal dependency of
  `adapter-snmp` behind the feature `fuzzing`.

If the maintainer has IMEdge fuzz the decoding where it lives instead, this ticket closes with a
pointer to that target in the overview, and this workspace gains no target.

The target takes the bytes of one answer, community or v3, and decodes them through the seam of
`adapter-snmp`, which names no type of `proto-snmp` or async-snmp in its public items. The weekly
workflow runs it, as it runs the six.

## Acceptance criteria

- [ ] Given `crates/fuzz`, when `scripts/check-all.sh` builds and lints the workspace, then a
      target named for the decoding of an answer builds, and `cargo fuzz list --fuzz-dir
      crates/fuzz` lists it.
- [ ] Given the seeds of that target under `crates/adapter-snmp/tests/fuzz/<target>/`, among them
      a community answer, a v3 answer, a truncated answer, and a length longer than the bytes,
      when `crates/adapter-snmp/tests/fuzz_replay.rs` replays them, then each decodes or is refused
      without a panic.
- [ ] Given `crates/fuzz` and the public items of `adapter-snmp`, when they are read, then no item
      outside `adapter-snmp` names a type of `proto-snmp` or async-snmp.
- [ ] Given `.github/workflows/fuzz.yml`, when its budget is read, then its comment counts seven
      targets, and its timeout holds seven of ten minutes each and the build before them.

## Read first

- Touches: `crates/adapter-snmp/src/fuzzing.rs`, `crates/adapter-snmp/Cargo.toml`,
  `crates/fuzz/Cargo.toml`, `crates/fuzz/fuzz_targets/`, `crates/adapter-snmp/tests/fuzz/`,
  `crates/adapter-snmp/tests/fuzz_replay.rs`, `.github/workflows/fuzz.yml`, and, by the way the
  maintainer chooses, the root `Cargo.toml` and `deny.toml`.
- ADRs: API-snmp-through-proto-snmp (clauses 1, 4, and 7), OPS-rust-toolchain-with-fuzzing
  (clauses 10 and 11, and the corpus).
- Specification: Q-8.
- Pattern: `crates/fuzz/fuzz_targets/snmp_system.rs` and its seeds.

## Blocked by

- None (can start immediately)

## Mode

with the human. By the conditions of NUC-large-work-is-planned §10:

- Tests decide the criteria: the build of the target, the replay of its seeds, and the read of the
  workflow's budget.
- The scope is not isolated: each way passes through a decision that is the maintainer's. One
  supersedes an accepted ADR, which he accepts. The other changes `proto-snmp` in IMEdge, a
  repository outside this one, and raises the pinned rev. A wrong result costs more than one
  revert.
- It touches no credential function of DEV-agent-harness-of-three clause 11. A v3 answer decoded
  from bytes reaches no key of this workspace.

Once the maintainer has chosen the way, and the rev or the ADR stands on `main`, he may set this
*Mode* to unattended; it then answers NUC-large-work-is-planned §10 anew, with the stop: a
criterion that asks to change the ADR chosen, the pinned rev, or IMEdge, or two attempts at a
criterion that fail.
