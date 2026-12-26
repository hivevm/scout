# OPS-mutants-as-declared-sensor: A sensor that nuc.toml declares runs cargo-mutants on the lines a branch changes, so that a test seen to fail is shown, not claimed

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `.devcontainer/devcontainer.json`, the toolchain steps of `.github/workflows/checks.yml`, the `[[check]]` tables of `nuc.toml` that run the sensor and its self-test, `scripts/report-mutants.sh` and its self-test `scripts/test-report-mutants.sh`, `.github/scripts/check-pins.sh`, the *Proof* of a hand-off that changes the crates
- **Supersedes:** [OPS-mutants-on-the-diff](OPS-mutants-on-the-diff.md)

## Context

This ADR carries over every clause of [OPS-mutants-on-the-diff](OPS-mutants-on-the-diff.md).
Clauses 1 to 7 keep their numbers and their words. It changes only the paths that move with the
take-up of template v0.16.0 and what the runner of v0.14.3 decided:

- The sensor is `scripts/report-mutants.sh`, with its self-test `scripts/test-report-mutants.sh`.
  The upgrade notes of template v0.16.0 rename a project's own sensors so. nuc's rule
  `traceability/sensor-tests` asks the self-test of a script `scripts/sensor-<name>.sh` to cite
  the ADR that v0.16.0 supersedes. It is still a sensor script under `scripts/`, as clause 3
  asks.
- A `[[check]]` table of `nuc.toml` runs the sensor, and another its self-test, in place of the
  lines of the runner.
- The *Applies to* and the *Enforcement* name the pin check at `.github/scripts/check-pins.sh`.
- The *Context* cites the clause on sensors of the ADR that decides the checks under v0.16.0,
  `NUC-checks-run-by-nuc §4`, in place of the clause the runner rested on. Both say the same:
  a sensor reports without failing, until a decision makes it a check.

Template v0.15.0 removed the runner, and this project takes up v0.16.0 from v0.14.3.
`nuc` runs the template's checks from the list it carries, and a project declares its own checks
and sensors as `[[check]]` tables of `nuc.toml`.

The design revision of 2026-12-23 read the reviews of the tickets 01 to 05 and 15 of the feature
spec `snmp-discovery`: 18 rounds over six merged pull requests. Four of those branches took three
or four rounds. One class of finding came back in almost every round: a test that does
not decide its criterion.

- Ticket 15: the test of criterion 4 passed before the change. In the second round a mutation of
  the code passed all 60 tests. In the third, mutations of an ordering and of the scope of an alias
  survived.
- Ticket 03: a test asserted a count, not which devices. The rule "stronger, then more" had no
  test.
- Tickets 05, 15, and 04: guards and fallbacks that no test reached were deleted after review.

[`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done) asks for a regression test
that fails before the fix. The hand-off of the review skill asks for each new test "as seen to
fail". Only the implementer sees that. The reviewer works on a read-only diff. Almost every review
lists those claims under *Could not confirm*. When reviewers did mutate the code, in a clone under
`/tmp`, they found tests that decided nothing. Each such finding cost a round.

The quality goal it serves is **Q-3**, trustworthy results. The tests of the domain modules are
the measure that every derived record carries its evidence, and a test that decides nothing
measures nothing.

[OPS-dev-container-with-nuc](OPS-dev-container-with-nuc.md) leaves "tools for mutation testing"
out of scope. [OPS-rust-toolchain-gated-by-nuc](OPS-rust-toolchain-gated-by-nuc.md) gates on
clippy, rustfmt, the tests, and cargo-deny. [NUC-checks-run-by-nuc §4](NUC-checks-run-by-nuc.md)
lets a sensor report without failing, until a decision makes it a check.

The predecessor was drafted by the design revision without the interrogation of the `propose-adr`
skill. Its three open questions stand under *Consequences*: the first with the maintainer's
answer, the other two as follow-ups.

## Decision

We will run cargo-mutants on the lines a branch changes under `crates/` as a sensor that reports
each mutant that survives.

1. The Dev Container must install cargo-mutants once at its creation by
   `cargo install --locked cargo-mutants --version <pinned>`, with the version pinned in
   `.devcontainer/devcontainer.json`, as it installs cargo-deny.
2. The CI job must install cargo-mutants by the same command and the same version.
3. A sensor script under `scripts/` must run `cargo mutants --in-diff` on the diff of the branch
   against its base, limited to the files under `crates/`.
4. The sensor must report each surviving mutant by its file, line, and replacement. It must report
   the count of mutants it tested, caught, survived, and timed out.
5. The sensor must fail nothing. A survivor is a finding for the review, not a red run.
6. The sensor must report and exit cleanly when the diff changes no Rust source.
7. A hand-off of a branch that changes `crates/` must state the sensor's counts under *Proof*,
   and must give each survivor a reason or a test.

**Out of scope:**

- Whether a survivor later fails the run. That turns the sensor into a check by a superseding ADR.
- A run of cargo-mutants over the whole workspace, on a schedule.
- Coverage of lines by a second tool.
- Fuzzing, which its own scheduled workflow decides.

## Latitude

- The pinned version of cargo-mutants. A raise changes the definition and the CI job together and
  needs no ADR.
- The timeout of a mutant and the parallelism of the run. They need no ADR.
- Mutants excluded by an attribute or a configuration file of cargo-mutants, each with its reason
  beside it. They need no ADR.

## Alternatives considered

- **No tool: the implementer states the edit that makes each test fail** — today's practice. The
  reviewer cannot confirm it without a clone, and the reviews show that the claim was often
  wrong.
- **Line coverage of the added lines, by cargo-llvm-cov** — it finds an arm that no test reaches.
  It does not find a test that reaches a line and asserts nothing about it, which was the larger
  class.
- **cargo-mutants on the whole workspace** — complete, but its cost grows with every crate. The
  diff is where the review looks.
- **A check that fails on a survivor** — stricter. Equivalent mutants and slow ones would make a
  red run that nobody can fix in the code. A sensor first shows how often that happens.

## Sources / Prior art

- cargo-mutants, *Incremental tests of modified code*, read on 2026-12-23 —
  <https://mutants.rs/in-diff.html>: `--in-diff <file>` tests only the mutants that overlap the
  changed regions of a diff in the format of `git diff`. It can combine with other filters. Edits in
  one region can leave code elsewhere less well tested.
- cargo-mutants, *Incremental tests of pull requests* — <https://mutants.rs/pr-diff.html>: the
  example workflow diffs against the base branch.
- The source of cargo-mutants 27.0.0 on docs.rs —
  <https://docs.rs/crate/cargo-mutants/27.0.0/source/src/in_diff.rs>: an empty diff, or one that
  changes no Rust source, is an error of its own, and the same file maps both to a successful
  exit. Decision 6 rests on that.
- The review logs of the tickets 01 to 05 and 15 of `snmp-discovery`, which hold the mutations
  reviewers ran by hand.
- `docs/adr/NUC-checks-run-by-nuc.md` and the upgrade notes of template v0.16.0, read on
  2026-12-26: clause 4 on sensors, and step 7 of the notes, which declares a project's own
  sensor and its self-test as `[[check]]` tables.

Not confirmed: the version that introduced `--in-diff`, the time a run takes on this workspace,
and whether `--in-diff` reads a diff from standard input.

## Consequences

- Positive: the reviewer reads which mutants survive instead of trusting "seen to fail". The
  class of finding that cost most rounds is shown before the review starts.
- Positive: a fallback that no test reaches shows as a survivor. That is the rule "A fallback
  stands only with the test that reaches it" of `docs/CONVENTIONS.md`.
- Negative / trade-offs: each mutant builds and runs the tests. A branch of several hundred lines
  in a domain module may take minutes. The sensor runs in `nuc gate` beside checks that already
  took 47 to 198 s a run under the runner of v0.14.3.
- Negative / trade-offs: `cargo install` builds one more tool from source at the creation of the
  container and in CI.
- Negative / trade-offs: some survivors are equivalent mutants. Each needs a reason in the
  hand-off.
- The maintainer answered the predecessor's first follow-up: the sensor runs cargo-mutants in
  CI and by hand, never in a local run of the gate.
- Follow-ups, which the predecessor left for the maintainer:
  - whether the hand-off clause belongs here or in the conventions;
  - the time a run takes on the branch of ticket 04 of `snmp-discovery`.

## Enforcement

- `.github/scripts/check-pins.sh` must fail when the version of cargo-mutants differs between
  the Dev Container and the CI job. Its self-test cites this ADR with
  `Verifies: OPS-mutants-as-declared-sensor`.
- The sensor's self-test `scripts/test-report-mutants.sh` must cite this ADR with
  `Verifies: OPS-mutants-as-declared-sensor`. It must decide that a diff without Rust source
  reports cleanly, and that a fixture crate with an untested branch reports one survivor.
- A `[[check]]` table of `nuc.toml` runs `scripts/report-mutants.sh`, and another runs its
  self-test. `nuc gate` starts each table on every run. Where the sensor then runs
  cargo-mutants is the sensor's own: in CI and by hand, as the maintainer's answer under
  *Consequences* says.

**Not mechanically decidable:** that a hand-off gives each survivor a reason or a test. The review
reads it.
