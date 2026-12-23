# OPS-rust-toolchain: Rust 1.100 in one Cargo workspace, gated by clippy, rustfmt, the tests, and cargo-deny

- **Status:** ⚪ superseded by OPS-rust-toolchain-with-fuzzing
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/`, `scripts/check-build.sh`, `.github/workflows/checks.yml`, the README's Build, Test & Run section, `scripts/host/github/check-pins.sh`
- **Role:** toolchain

## Context

The specification asks for one solution in a memory-safe language that runs on Linux
([Constraints](../SPECIFICATION.md#constraints)). It reuses the Rust crates of IMEdge and of
opamp-fleet ([Strategy](../SPECIFICATION.md#strategy), item 4). The extraction of their SNMP,
ICMP, and TCP parts is planned as neutral crates
([Assumptions](../SPECIFICATION.md#assumptions)). Rust is memory-safe without a garbage
collector, so it also serves the collector's rate and the scale target of Q-5.

The quality goals that weigh on the toolchain:

- **Q-1** and **Q-7**: credentials and authentication code must not suffer memory errors. Rust
  excludes them outside `unsafe`.
- **Q-4**: the core must not depend on an adapter. Separate crates make a wrong dependency a
  manifest entry that a check can read.
- **Q-6**: the domain suite must run without a network. `cargo test` runs it in-process.
- **Q-8**: the parsers of device data must survive hostile input. Fuzzing comes when the first
  parser lands.

The license constraint asks that each dependency be checked for Apache-2.0 compatibility before
it is added ([Constraints](../SPECIFICATION.md#constraints)). A check by hand is forgotten, so a
tool reads `Cargo.lock` on every push.

The project is complex and its single maintainer works with coding agents. The toolchain catalogue
offers three forms: the linter's own rules first, one tool per kind, and mutation testing on a
schedule. The maintainer chose the first form with a license and advisory gate added, and a pinned
version.

## Decision

We will build the system as one Cargo workspace on Rust 1.100, Edition 2024, gated before every
push by rustfmt, clippy, the tests, and cargo-deny.

1. The file `rust-toolchain.toml` must pin the channel `1.100` with the components `rustfmt` and
   `clippy`.
2. A raise of the pinned version must be a commit of its own.
3. Every crate must live under `crates/` and must be a member of the workspace.
4. The script `scripts/check-build.sh` must run these commands in this order:
   1. `cargo fmt --all --check`
   2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
   3. `cargo build --workspace --locked`
   4. `cargo test --workspace --locked`
   5. `cargo deny --locked check licenses advisories bans sources`
5. The workspace must enable the clippy lints `too_many_lines` and `cognitive_complexity` as
   warnings, which `-D warnings` turns into failures.
6. `scripts/check-all.sh` must invoke `scripts/check-build.sh` with a `run` line.
7. The one job of `.github/workflows/checks.yml` must set up the toolchain and cargo-deny as steps
   before it calls `scripts/check-all.sh`.
8. `deny.toml` must allow only licenses compatible with Apache-2.0.
9. `deny.toml` must deny every crate source other than crates.io, unless a git source is listed by
   name.

The README's **Build, Test & Run** section names the commands:

- **Build:** `cargo build --workspace --locked`
- **Test:** `cargo test --workspace --locked`
- **Lint:** `scripts/check-build.sh`, which runs rustfmt, clippy, and cargo-deny with the build
  and the tests
- **Run:** the binary of the `app` crate, once it exists

**Out of scope:**

- The split into crates and the direction of their dependencies, which the shape of the code
  decides.
- Mutation testing and fuzzing. They join as a scheduled workflow when the first parser of device
  data lands. Q-8 then needs a fuzz target per parser.
- The async runtime, the serialization format, and the database. Each is decided when the work
  first needs it.
- How the workflows reference actions, which the supply chain decides.

## Latitude

- The test runner may change, for example to one that runs the tests in parallel processes. A
  change of the runner keeps the commands of the README in step with the script and needs no ADR.
- A sensor of a further kind may join under the
  [toolchain catalogue](../../.agents/skills/propose-adr/concepts/toolchain.md). The design
  revision decides it, and the ADR that adds it supersedes this one.

## Alternatives considered

- **Go** — memory-safe and quick to build. The reused crates of IMEdge and opamp-fleet are Rust,
  so Go would mean writing SNMP, PKI, and transport a second time.
- **Floating `stable` channel** — always the newest compiler. A new clippy lint can then turn a
  push red without a commit, and the container, a clone, and CI can disagree.
- **The linter's own rules only, without cargo-deny** — the smallest form of the catalogue. The
  license constraint then rests on a reviewer remembering to read each new dependency.
- **One tool per kind at once** — mutation testing, fuzzing, and duplication finding from the
  first commit. Mutation testing and fuzzing measure code that does not exist yet, and the
  duplication tool of the catalogue needs Node.
- **A test runner other than `cargo test`** — faster on a large suite. The suite is empty today,
  and the standard runner needs no install.

## Sources / Prior art

- The current stable Rust release, read on 2026-12-22 from
  <https://static.rust-lang.org/dist/channel-rust-stable.toml>: 1.100.1 of 2026-11-25.
- The `rust-toolchain.toml` file of rustup —
  <https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file>.
- The Rust 2024 edition —
  <https://doc.rust-lang.org/edition-guide/rust-2024/index.html>.
- cargo-deny — <https://github.com/EmbarkStudios/cargo-deny>: licenses, advisories, bans, and
  sources from `Cargo.lock`.
- clippy's lints `too_many_lines` and `cognitive_complexity`, as the
  [toolchain catalogue](../../.agents/skills/propose-adr/concepts/toolchain.md) lists them for
  Rust.
- Birgitta Böckeler, *Sensors for coding agents* —
  <https://martinfowler.com/articles/sensors-for-coding-agents.html>.
- The concept document of the maintainer, which names Rust crates for every part of the system.

## Consequences

- Positive: memory safety outside `unsafe` serves Q-1, Q-7, and Q-8.
- Positive: the crates of IMEdge and opamp-fleet join without translation.
- Positive: the license constraint becomes a check that fails before a push.
- Positive: crates as the unit make the dependency direction of Q-4 visible in the manifests.
- Negative / trade-offs: Rust builds slowly, and a cold CI run pays for it until a cache is set
  up.
- Negative / trade-offs: the pinned version ages. Somebody must raise it on purpose.
- Negative / trade-offs: cargo-deny's advisory database changes without a commit. A new advisory
  can turn a push red that changed nothing in `Cargo.lock`.
- Follow-ups: the Dev Container needs the toolchain and cargo-deny, which the environment
  decides.
- Follow-ups: the CI job needs a cache for the target directory and the registry.
- Follow-ups: the scheduled workflow for mutation testing and fuzzing.
- Follow-ups: the locally changed async-snmp, which needs a git source or a vendored copy that
  `deny.toml` allows by name.

## Enforcement

- The tests of the golden path cite this ADR with `Verifies: OPS-rust-toolchain`, and the ADR
  flips to accepted with them.
- `scripts/check-build.sh` fails on a formatting difference, a clippy warning, a failing build or
  test, and a license, advisory, ban, or source that `deny.toml` does not allow.
- `scripts/test-check-build.sh` holds the steps of clause 4 and their order with a stub `cargo`,
  and cites this ADR with `Verifies: OPS-rust-toolchain`. The golden path's tests still decide
  that the toolchain builds real code.
- The rule `github/check-lists` of `scripts/host/github/check-github.sh` holds the one job, the
  local runner, and the required checks together.
- `scripts/host/github/check-pins.sh` fails on two differences. The Rust version of
  `rust-toolchain.toml` differs from the one the Rust Feature of the Dev Container names. The
  version of cargo-deny differs between the Dev Container and the CI job. Its self-test cites this
  ADR.
- `Cargo.toml` decides clauses 3 and 5 once the golden path brings it: every crate lives under
  `crates/`, and the workspace enables the two clippy lints. Until then no crate exists. The
  reviewer of the golden path holds both clauses.
