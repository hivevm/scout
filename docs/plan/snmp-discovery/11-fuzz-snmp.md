# Ticket: Fuzzing of the SNMP decoding on a schedule

## What to build

Q-8 asks that every parser of device data reject malformed input without a crash, a hang, or
unbounded memory. The SNMP adapter decodes device answers into observations; this ticket adds a
fuzz target for each decoding path the adapter owns, run by a scheduled workflow of its own. The
toolchain ADR leaves fuzzing out of scope, so a superseding ADR comes first through
`propose-adr`.

The maintainer chose on 2026-12-22, for the ADR to record: cargo-fuzz with libFuzzer on a nightly
toolchain, weekly, in a workflow of its own. libfuzzer-sys is partly under NCSA, which
`deny.toml` admits for the fuzz crate alone. A crash input becomes a regular test.

## Acceptance criteria

- [ ] Given the fuzz targets, when the scheduled workflow runs for its set time, then it reports
      no crash, no timeout, and no out-of-memory, or fails with the input that caused it.
- [ ] Given a crash input found by the fuzzer, when it is added to the corpus, then a regular test
      replays it and passes once the fix lands.
- [ ] The workflow is a scheduled workflow, not a step of the one checks job, and references its
      actions as SEC-action-references decides.

## Read first

- Touches: `fuzz/`, `.github/workflows/`, `crates/adapter-snmp/`, `docs/adr/`
- Specification Q-8; OPS-rust-toolchain's *Out of scope* and *Latitude*.
- The toolchain catalogue's entry, `.agents/skills/propose-adr/concepts/toolchain.md`.
- Seam: the decoding functions of the SNMP adapter.

## Blocked by

- docs/plan/snmp-discovery/09-snmp-neighbours.md

## Mode

with the human — it supersedes the toolchain ADR and adds a workflow, both the maintainer's to
decide.
