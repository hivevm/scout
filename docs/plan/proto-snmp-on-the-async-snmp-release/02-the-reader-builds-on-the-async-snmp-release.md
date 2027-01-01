# Ticket: The reader builds on the async-snmp release, with no patch and no copy

<!-- Cut from docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01, the tracer
     bullet; recut on 2027-01-01 to the limit of NUC-large-work-is-planned §3, as the maintainer
     asked: the new tests of the decoding went to ticket 06, the checks of the lock file and of a
     patch under another key to ticket 07. The decisions cited by number are the maintainer's
     answers of 2027-01-01, as the spec's header says. -->

## What to build

The SNMP reader builds on `proto-snmp` of IMEdge's `main` and on the async-snmp 0.20.2 release
from crates.io, as the proposed ADR `API-proto-snmp-on-the-release` decides, and reads what it
read before.

- The pin of `proto-snmp` moves to the head of IMEdge's `main` when this ticket starts, read with
  `gh`, with its CI green (decision 1). The `[patch.crates-io]` entry of the workspace goes.
- The dev-dependency on async-snmp becomes `=0.20.2` (decisions 2 and 12). The test agents under
  `crates/adapter-snmp/tests/support/`, and each test file that names async-snmp, move to its
  interface. IMEdge's `crates/imedge-adapter-snmp/tests/common/agent.rs` at the pinned commit
  shows the 0.20.2 form; code taken over from it is named in `NOTICE`.
- The padding test moves to the interface of 0.20.2, after IMEdge's
  `crates/proto-snmp/tests/des_padding.rs` at the pinned commit (decision 5).
- The architecture test checks the rules of the build on the manifests in place of the patch,
  each with a test that feeds it a violation: no patch of async-snmp under its name, and
  async-snmp only as a dev-dependency with an exact requirement. The check names no number
  (decision 12). The check that only `adapter-snmp` names the libraries stays.
- `NOTICE` drops its async-snmp entry and names the new commit (decision 6). `deny.toml` gives the
  git source its new reason.
- `docs/ARCHITECTURE.md` names the release instead of IMEdge's copy, in the entry of
  `adapter-snmp` and in that of the fuzz targets, where it names as stale the seventh item of the
  list "The choices this ADR carries over" in the *Context* of OPS-rust-toolchain-gated-by-nuc,
  "What the targets reach" (decision 8).
- The v3 pace stays as it is, as the spec says why. `ENGINE_KNOWN_FOR`, `MOST_ENGINES`, and
  `Engines` do not change. A comment of them that names the library's behaviour may cite 0.20.2.
- Each test, comment, and manifest line this ticket writes that cites the ADR cites the successor.
  The old ADR stays accepted; ticket 05 moves the citations that remain.

This must stay one ticket: once the patch goes, the architecture test fails, the test agents on
0.18.1 do not compile on 0.20.2, and clause 7 of `API-proto-snmp-on-the-release` moves the pin
and `NOTICE` in one commit. The estimate, read at `main` 5c5f2db7 and in IMEdge from `163a4ede`
to `7c7c62a7`, is about 390 changed lines without `Cargo.lock`:

- `crates/app/tests/architecture.rs` about 140: the check of the patch and its tests replaced, the
  requirement made exact, six `Verifies:` lines;
- the support module about 65: IMEdge's agent took +61 −43 for the same move, 104 lines, of
  which about 35 serve its recording agent (the writer of sets, the handler under `1.3`, and
  their comments), which the reader's module does not have;
- the other test files about 15, as IMEdge's padding test moved in comments alone;
- `NOTICE` 22, `docs/ARCHITECTURE.md` 10, the manifests and `deny.toml` 15, comments of `src/` 6;
- the deletion of this file, 119.

## Acceptance criteria

- [ ] Given the workspace, when `cargo metadata --format-version 1 --locked` is read for
      async-snmp, then exactly one package of that name stands in it, from crates.io, at 0.20.2,
      the root `Cargo.toml` has no `[patch]` section, and `proto-snmp` comes from
      `https://github.com/mbrigl/imedge` at a full `rev` that `gh` shows on IMEdge's `main` after
      `5f64ce79`; the hand-off names the `gh` command and its output, and names the CI run of
      that commit and its result.
- [ ] Given the architecture test, when it runs on the workspace, then each of its rules of the
      build passes, and for each a test that hands the check a violation sees it fail: a patch of
      async-snmp under its name, a dev-dependency requirement that is not exact, and a normal or
      build dependency on async-snmp. Each cites the successor ADR.
- [ ] Given a responder that answers a DES and a 3DES query with a whole block of padding after a
      scoped PDU a multiple of eight octets long, when the reader queries it, then it reads both
      answers into observations.
- [ ] Given the relay test `a_v3_job_keeps_the_rate_per_target_with_its_engine_discovery`, when
      it runs on the new library, then it passes with its assertions unchanged, and
      `git diff <base>...HEAD -- crates/adapter-snmp/src/` changes no line but comments.
- [ ] Given every test of `adapter-snmp` at `<base>`, when the suite runs, then each passes; a
      test whose assertion changed names its reason in the hand-off, and
      `git diff <base>...HEAD --stat` removes no test file but for a reason named there.
- [ ] Given the two manifests, `NOTICE`, `deny.toml`, and `docs/ARCHITECTURE.md`, when
      `grep -nw "patch\|copy" Cargo.toml crates/adapter-snmp/Cargo.toml NOTICE deny.toml
      docs/ARCHITECTURE.md; grep -n "0\.18" Cargo.toml crates/adapter-snmp/Cargo.toml NOTICE
      deny.toml docs/ARCHITECTURE.md` runs, then it prints no line that names the copy or the
      patch as the current build, and `NOTICE` names the new commit, and carries the copyright
      notice of IMEdge's `LICENSE` at it and the MIT permission notice.
- [ ] Given the change, when `git diff --shortstat <base>...HEAD -- . ':!Cargo.lock'` runs, then
      it counts at most 400 changed lines, or the hand-off names the excess among its doubts.
- [ ] Given the change, when `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md`
      runs, then it prints nothing, and `nuc gate` passes, `cargo deny` with the new transitive
      dependency `nix` among them.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `Cargo.toml`, `Cargo.lock`, `crates/adapter-snmp/Cargo.toml`,
  `crates/adapter-snmp/tests/` (the support module, `des_padding.rs`, each file that names
  async-snmp), `crates/app/tests/architecture.rs`, `NOTICE`, `deny.toml`,
  `docs/ARCHITECTURE.md`. The ADRs that bind them, by `nuc sense binding-adrs --compact` with a
  `--path` for each, the proposed `API-proto-snmp-on-the-release` among them.
- The spec, *Implementation decisions*, for what the planning session read in 0.20.2.
- IMEdge at the pinned commit, read with `gh`: `crates/proto-snmp/tests/des_padding.rs`,
  `crates/imedge-adapter-snmp/tests/common/agent.rs`, `crates/proto-snmp/LICENSE`.
- The golden path: the present checks of the build in `crates/app/tests/architecture.rs` and
  their violation tests; the responder of `crates/adapter-snmp/tests/des_padding.rs`.
- `docs/CONVENTIONS.md` on tests, and the conventions it names for a test's oracle.

## Blocked by

- None (can start immediately)

## Mode

with the human:

- it implements an ADR that is still proposed, whose review the maintainer gives;
- it changes the supply chain: a new commit of a git source, a new transitive dependency, and the
  lock file;
- it leaves the credential mapping alone, so DEV-agent-harness-of-three clause 11 does not force
  the mode.

Stop: where a test of the reader fails on the new library in a way a moved agent does not
explain, where the relay test needs a changed assertion, or where the reader's code needs more
than a comment to build on the pinned commit, the session writes the case into this file,
commits it on the branch, and hands off. The pace, the reader's rules, or the spec's premise of
an unchanged public interface of `proto-snmp` would then change, which the maintainer decides.
