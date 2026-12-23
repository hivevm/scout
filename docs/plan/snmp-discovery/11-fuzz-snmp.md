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

- Touches: `crates/fuzz/`, `.github/workflows/`, `crates/adapter-snmp/`, `docs/adr/`
- Specification Q-8; OPS-rust-toolchain's *Out of scope* and *Latitude*.
- The toolchain catalogue's entry, `.agents/skills/propose-adr/concepts/toolchain.md`.
- Seam: the decoding functions of the SNMP adapter.

## Blocked by

- docs/plan/snmp-discovery/09-snmp-neighbours.md

## Mode

with the human — it supersedes the toolchain ADR and adds a workflow, both the maintainer's to
decide.

## State

2026-12-23: stopped at the ADR, as the *Mode* says. No workflow and no code are written.

- Proposed: `docs/adr/OPS-rust-toolchain-with-fuzzing.md`, which supersedes OPS-rust-toolchain and
  waits for the maintainer. It carries over clauses 1 to 9 with their numbers. Clause 5 names
  `iter_over_hash_type`, which `Cargo.toml` already enables. Its *Decision* follows the
  recommendations below. The answers revise it before the code.
- *Read first* names `fuzz/`. With question 1 (a) the crate lives at `crates/fuzz/` instead, so
  that path is left as it stands until the answer.
- Seam found: the decoding functions of `crates/adapter-snmp/src/read.rs` and
  `crates/adapter-snmp/src/neighbours.rs` are private and take async-snmp's `Value`.
  API-snmp-through-proto-snmp §1 forbids a public item of `adapter-snmp` that names that type, and
  any crate but `adapter-snmp` that depends on async-snmp. A target therefore feeds bytes or types
  of the adapter's own through a seam of `adapter-snmp`.

Questions for the maintainer, one batch. Each names the alternatives and the recommendation; the
ADR's *Context* gives the reasons.

1. **Where the fuzz crate lives:** (a) `crates/fuzz`, a member of the workspace, run with
   `--fuzz-dir crates/fuzz`, one lock, one patch, one cargo-deny run, built and linted on every
   push; (b) `fuzz/` as a workspace of its own, which needs an exception to clause 3, a second
   copy of the async-snmp patch, and a second cargo-deny run; (c) targets inside `adapter-snmp`,
   which puts NCSA into a shipped crate. Recommended: (a).
2. **The nightly:** (a) a dated nightly pinned in the workflow, raised in a commit of its own;
   (b) the floating `nightly`; (c) stable with `--sanitizer none`. Recommended: (a).
3. **The budget:** (a) ten minutes per target, `-timeout=10`, `-rss_limit_mb=2048`; (b) one
   budget for the whole run; (c) an hour per target. Recommended: (a).
4. **The corpus:** (a) seeds and crash inputs committed under
   `crates/adapter-snmp/tests/fuzz/<target>/`, the grown corpus in the workflow's cache; (b) the
   grown corpus committed too; (c) nothing kept between runs. Recommended: (a).
5. **A finding reaches you by:** (a) a red run with the input as an artifact, the workflow on
   `contents: read`; (b) an issue opened by the workflow, which needs `issues: write`.
   Recommended: (a).
6. **The rule `github/check-lists`:** (a) a `# Not a gate:` line in `scripts/check-all.sh` names
   the fuzz workflow, stretching a line meant for publishing workflows; (b) a new kind of line,
   which changes a template script and belongs in a template finding. Recommended: (a).
7. **What the targets reach:** (a) only the decoding `adapter-snmp` owns, from values to
   observations; (b) also async-snmp's BER decoding of an answer, through the seam of
   `adapter-snmp`, where async-snmp offers a decoding from bytes, else a backlog item for IMEdge.
   Recommended: (b).
8. **The Dev Container:** (a) installs neither the nightly nor cargo-fuzz; reproduction by hand,
   the replay test on stable; (b) installs both at creation. Recommended: (a).

2026-12-23: the maintainer answered all eight questions as recommended: 1 (a), 2 (a), 3 (a),
4 (a), 5 (a), 6 (a), 7 (b), 8 (a). He accepts the text of
`docs/adr/OPS-rust-toolchain-with-fuzzing.md`. Its status stays proposed in this branch; the
dispatcher flips it and OPS-rust-toolchain's, and moves the citations, at the hand-off. The fuzz
crate lives at `crates/fuzz/`, and *Read first* names that path now. The work goes on by
`work-tickets` section 1 against the ADR.

For the implementing session, not the ADR: the seam, as a cargo feature `fuzzing` of
`adapter-snmp` that exposes `#[doc(hidden)]` functions. With 1 (a), a build of the whole
workspace unifies the feature.
