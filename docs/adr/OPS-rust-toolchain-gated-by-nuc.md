# OPS-rust-toolchain-gated-by-nuc: Rust 1.100 in one Cargo workspace, gated through nuc by clippy, rustfmt, the tests, and cargo-deny, and fuzzed weekly by cargo-fuzz

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/`, `scripts/check-build.sh`, the `[[check]]` table of `nuc.toml` that runs it, `.github/workflows/checks.yml`, `.github/workflows/fuzz.yml`, the `not_gates` entry of `nuc.toml`, the README's Build, Test & Run section, `.github/scripts/check-pins.sh`
- **Supersedes:** [OPS-rust-toolchain-with-fuzzing](OPS-rust-toolchain-with-fuzzing.md)
- **Role:** toolchain

## Context

This ADR carries over every clause of
[OPS-rust-toolchain-with-fuzzing](OPS-rust-toolchain-with-fuzzing.md). Clauses 1 to 14 keep their
numbers. It changes only what the runner of v0.14.3 decided and the paths that move with the
take-up of template v0.16.0:

- Clause 6: a `[[check]]` table of `nuc.toml` runs `scripts/check-build.sh`, in place of a line
  of the runner.
- Clause 7: the toolchain steps of the CI job come before the step that runs `nuc gate --ci`, in
  place of the step that called the runner.
- Clause 13: the fuzz workflow stands under `not_gates` of `nuc.toml`, in place of a line of the
  runner that exempted it.
- The *Enforcement* names nuc's rule `github/check-lists` in place of the runner's discovery, and
  the pin check at `.github/scripts/check-pins.sh`.

Template v0.15.0 removed the runner, and this project takes up v0.16.0 from v0.14.3.
`nuc` runs the template's checks from the list it carries, and a project declares its own checks
as `[[check]]` tables of `nuc.toml`. Clauses 6, 7, and 13 of the predecessor named the runner, so
they could no longer be met.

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
- **Q-8**: every parser of device data must reject malformed input without a crash, a hang, or
  unbounded memory. The specification measures it by fuzz tests of each parser that run without
  a crash for a set time, in CI or in a scheduled job. Memory safety does not cover a panic, an
  endless loop, or an allocation sized by the input.

The license constraint asks that each dependency be checked for Apache-2.0 compatibility before
it is added ([Constraints](../SPECIFICATION.md#constraints)). A check by hand is forgotten, so a
tool reads `Cargo.lock` on every push.

The project is complex and its single maintainer works with coding agents. The toolchain catalogue
offers three forms: the linter's own rules first, one tool per kind, and mutation testing on a
schedule. The maintainer chose the first form with a license and advisory gate added, and a pinned
version. Fuzzing joined once the first parser of device data had landed: the SNMP adapter decodes
the answers of a device into observations, among them the LLDP and CDP neighbour tables.

### What fuzzing brings

The maintainer chose on 2026-12-22:

- cargo-fuzz with libFuzzer, on a nightly toolchain;
- a run once a week, in a workflow of its own, not in the one job of the checks;
- the license NCSA admitted for the fuzz crate alone;
- a crash input that becomes a regular test.

The forces behind each:

- **Nightly.** cargo-fuzz passes unstable `-Z` flags to the compiler for its sanitizers, so it
  needs a nightly compiler and a C++ compiler. The build, the tests, and the lints stay on the
  pinned stable 1.100.
- **NCSA.** libfuzzer-sys 0.4.13 carries `(MIT OR Apache-2.0) AND NCSA`. The NCSA part is the
  libFuzzer sources of LLVM. The allow list of `deny.toml` does not hold NCSA. cargo-deny's
  `exceptions` admit a license for one named crate, so the allow list stays as it is.
- **A schedule.** A run long enough to find something is too slow to gate a push. The catalogue
  puts a slow sensor on a schedule of its own.
- **The one job.** nuc's rule `github/check-lists` holds that every job of a workflow runs
  `nuc gate --ci`, unless `nuc.toml` names the workflow under `not_gates`.
- **The seam.** API-snmp-through-proto-snmp lets only `adapter-snmp` depend on proto-snmp or
  async-snmp. Its public items must not name their types. A fuzz target therefore reaches the
  decoding through `adapter-snmp` with input of its own types or bytes.
- **The lint.** The design revision of 2026-12-23 enabled the clippy lint `iter_over_hash_type`
  in the workspace. A loop over a `HashMap` had let the order of the map reach a result. Clause 5
  names it.

### The choices this ADR carries over

The predecessor put eight questions to the maintainer and took the recommendation of each. The
decision below holds each:

1. **Where the fuzz crate lives:** `crates/fuzz`, a member of the workspace, run by
   `cargo fuzz --fuzz-dir crates/fuzz`. It is cargo-fuzz's default, it leaves clauses 3 and 4 as
   they are, and it keeps the targets from rotting between weekly runs. Every build then compiles
   libFuzzer's C++ once per cache.
2. **The nightly:** a dated nightly, such as `nightly-2026-12-22`, pinned in the fuzz workflow. A
   raise is a commit of its own, as clause 2 asks of the stable version.
3. **The budget of a run:** ten minutes per target, `-timeout=10` seconds per input, and
   `-rss_limit_mb=2048`. The job's timeout covers the sum. A hang beyond ten seconds and a memory
   beyond 2 GiB count as findings of Q-8.
4. **The corpus:** the seeds and each crash input committed under
   `crates/adapter-snmp/tests/fuzz/<target>/`. The corpus the fuzzer grows is kept in the cache of
   the workflow, never committed. The regular test replays the committed inputs on every push.
5. **How a finding reaches the maintainer:** the run fails, and `actions/upload-artifact` keeps
   the crash input. GitHub mails the failure of a scheduled run. The workflow keeps
   `contents: read` as its only permission.
6. **The rule `github/check-lists`:** the fuzz workflow is exempt by name. It checks without
   gating a merge, and it runs `cargo fuzz` inline and no script under `scripts/`. Under the
   runner of v0.14.3, a line of the runner named it. Under v0.16.0, `not_gates` of `nuc.toml`
   names it.
7. **What the targets reach:** also the decoding of the BER bytes of an answer by async-snmp,
   through the seam of `adapter-snmp`, where async-snmp offers a decoding of an answer from bytes.
   Q-8 names every parser of device data, and the BER decoder is the first one an answer meets. A
   crash there is fixed in IMEdge's copy. Where async-snmp offers no such decoding, a backlog item
   takes it to IMEdge.
8. **The Dev Container:** it installs neither the nightly nor cargo-fuzz. The replay test runs on
   stable. A maintainer installs both by hand to reproduce a run. The pin check then holds nothing
   new.

How `adapter-snmp` exposes the seam is no question of this ADR. A cargo feature `fuzzing`, enabled
by the fuzz crate, may expose `#[doc(hidden)]` functions. With `crates/fuzz` in the workspace, a
build of the whole workspace unifies the feature, so the seam is compiled there too. A release
build of `app` alone leaves it out.

## Decision

We will build one Cargo workspace on Rust 1.100, gated by rustfmt, clippy, the tests, and
cargo-deny before every push, and fuzzed by cargo-fuzz weekly.

1. The file `rust-toolchain.toml` must pin the channel `1.100` with the components `rustfmt` and
   `clippy`.
2. A raise of the pinned version must be a commit of its own.
3. Every crate must live under `crates/` and must be a member of the workspace. The workspace
   must set Edition 2024.
4. The script `scripts/check-build.sh` must run these commands in this order:
   1. `cargo fmt --all --check`
   2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
   3. `cargo build --workspace --locked`
   4. `cargo test --workspace --locked`
   5. `cargo deny --locked check licenses advisories bans sources`
5. The workspace must enable the clippy lints `too_many_lines`, `cognitive_complexity`, and
   `iter_over_hash_type` as warnings, which `-D warnings` turns into failures.
6. A `[[check]]` table of `nuc.toml` must run `scripts/check-build.sh`.
7. The one job of `.github/workflows/checks.yml` must set up the toolchain and cargo-deny as steps
   before the step that runs `nuc gate --ci`.
8. `deny.toml` must allow only licenses compatible with Apache-2.0.
   - It may admit NCSA for the crate `libfuzzer-sys` alone, as an entry of `exceptions`.
   - It must deny `libfuzzer-sys` under `[bans]`, with the crate `fuzz` of `crates/fuzz` as its
     only wrapper.
9. `deny.toml` must deny every crate source other than crates.io, unless a git source is listed by
   name.
10. The crate `fuzz` under `crates/fuzz` must hold one cargo-fuzz target per parser of device
    data.
11. The workflow `.github/workflows/fuzz.yml` must run every target once a week, on a schedule.
    - It must build the targets with a nightly toolchain whose date the workflow pins.
    - It must install cargo-fuzz by `cargo install --locked cargo-fuzz --version <pinned>`.
    - It must run each target for ten minutes, with `-timeout=10` and `-rss_limit_mb=2048`.
    - It must fail on a crash, a timeout, or an out-of-memory, and must keep the input as an
      artifact of the run.
    - It must hold the permission `contents: read` and no other.
12. A raise of the pinned nightly or of cargo-fuzz must be a commit of its own.
13. `nuc.toml` must name `.github/workflows/fuzz.yml` under `not_gates`.
14. Each crash input of a target must be committed under `crates/<crate>/tests/fuzz/<target>/`.
    A regular test of that crate must replay every input there.

The README's **Build, Test & Run** section names the commands:

- **Build:** `cargo build --workspace --locked`
- **Test:** `cargo test --workspace --locked`
- **Lint:** `scripts/check-build.sh`, which runs rustfmt, clippy, and cargo-deny with the build
  and the tests
- **Run:** the binary of the `app` crate, once it exists
- **Fuzz:** `cargo +<pinned nightly> fuzz run --fuzz-dir crates/fuzz <target>`, which the weekly
  workflow runs

**Out of scope:**

- The split into crates and the direction of their dependencies, which the shape of the code
  decides.
- Mutation testing on a schedule. A sensor on the diff of a branch is decided apart.
- The async runtime, the serialization format, and the database. Each is decided when the work
  first needs it.
- How the workflows reference actions, which the supply chain decides.
- How a crate exposes its parsers to a fuzz target. The ticket decides it within
  API-snmp-through-proto-snmp.
- The parsers of a passive source. Each gets its target when it lands, by clause 10.

## Latitude

- The test runner may change, for example to one that runs the tests in parallel processes. A
  change of the runner keeps the commands of the README in step with the script and needs no ADR.
- A sensor of a further kind may join under the
  [toolchain catalogue](../../.agents/skills/propose-adr/concepts/toolchain.md). The design
  revision decides it, and the ADR that adds it supersedes this one.
- The weekday and hour of the fuzz workflow, and the cache of its corpus. They need no ADR.
- The seeds of a target and a dictionary of its input format. They need no ADR.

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
- **cargo-afl, AFL++ through Rust** — a fuzzer of equal standing. It needs its own build of
  AFL++ and a fork server, and the maintainer chose libFuzzer.
- **Property tests by proptest in the regular suite** — they run on stable on every push. They
  test the properties someone wrote down, with no coverage feedback, so they do not search the
  input space as a fuzzer does. They complement fuzzing and do not measure Q-8 as the
  specification states it.
- **Fuzzing in the one job of the checks** — every push would wait for it. A short run finds
  little, and a long one blocks the push.
- **NCSA in the allow list** — simpler to write. Every later crate under NCSA would then join
  without a decision.
- **The fuzz crate in a workspace of its own** — `fuzz/`, with its own `Cargo.lock`, as
  `cargo fuzz init --fuzzing-workspace=true` makes it. Clause 3 would need an exception, the
  patch of async-snmp a second copy, and cargo-deny a second run on the second lock.
- **The targets inside `adapter-snmp`**, with libfuzzer-sys as an optional dependency — NCSA
  would then enter the manifest of a crate that ships.
- **A floating nightly** — it needs no raise. A nightly that breaks then turns the weekly run red
  without a commit.
- **Stable with `--sanitizer none`** — it contradicts the choice of 2026-12-22, and cargo-fuzz
  documents nightly as required.
- **One budget for the whole run, or an hour per target** — the first splits a fixed time by the
  number of targets. The second finds more and spends more of the free minutes of the runner.
- **The grown corpus committed, or nothing kept between runs** — the first survives a lost cache
  and grows the repository with generated files. The second starts each run from the seeds.
- **An issue per finding** — the workflow would need the permission `issues: write`.
- **A new kind of exempting line in the template's runner** — it would have changed a script of
  the template, which a template finding proposes, not this project.
- **Targets that reach only the decoding `adapter-snmp` owns** — from the values of an answer
  to the observations. Q-8 names every parser of device data, and the BER decoder is the first
  one an answer meets.
- **The nightly and cargo-fuzz in the Dev Container** — every container would download a second
  toolchain.

## Sources / Prior art

- The current stable Rust release, read on 2026-12-22 from
  <https://static.rust-lang.org/dist/channel-rust-stable.toml>: 1.100.1 of 2026-11-25.
- The `rust-toolchain.toml` file of rustup —
  <https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file>.
- The Rust 2024 edition —
  <https://doc.rust-lang.org/edition-guide/rust-2024/index.html>.
- cargo-deny — <https://github.com/EmbarkStudios/cargo-deny>: licenses, advisories, bans, and
  sources from `Cargo.lock`. Its `exceptions` field of `[licenses]`, read on 2026-12-23 from
  `docs/src/checks/licenses/cfg.md` of its `main`, admits a license for named crates only.
- clippy's lints `too_many_lines` and `cognitive_complexity`, as the
  [toolchain catalogue](../../.agents/skills/propose-adr/concepts/toolchain.md) lists them for
  Rust, and `iter_over_hash_type`, of clippy's `restriction` group since Rust 1.76.
- cargo-fuzz — <https://github.com/rust-fuzz/cargo-fuzz>, read on 2026-12-23: it needs a nightly
  compiler for unstable flags and a C++ compiler. Its fuzz directory joins the existing workspace
  by default, and `--fuzzing-workspace=true` makes it a workspace of its own. Version 0.13.2 of
  2026-06-09 on crates.io.
- The Rust Fuzz Book — <https://rust-fuzz.github.io/book/cargo-fuzz/setup.html>: nightly for the
  `-Z` flag of the address sanitizer.
- libfuzzer-sys on crates.io, read on 2026-12-23: version 0.4.13 of 2026-06-04, license
  `(MIT OR Apache-2.0) AND NCSA`.
- libFuzzer's options `-max_total_time`, `-timeout`, and `-rss_limit_mb` —
  <https://llvm.org/docs/LibFuzzer.html#options>.
- Birgitta Böckeler, *Sensors for coding agents* —
  <https://martinfowler.com/articles/sensors-for-coding-agents.html>.
- The concept document of the maintainer, which names Rust crates for every part of the system.
- The rules `github/check-lists` and `checks/declared` of nuc 0.13.0, read on 2026-12-26 by
  `nuc explain`: a workflow under `not_gates` may run its own commands, and the one step
  `nuc gate --ci` stands for every `[[check]]` table.
- `docs/adr/NUC-checks-run-by-nuc.md`, `nuc.toml`, and the toolchain catalogue of template
  v0.16.0, read on 2026-12-26: the catalogue asks for a `[[check]]` table for each command of
  the README, which `nuc gate` runs in the hooks and in CI.

## Consequences

- Positive: memory safety outside `unsafe` serves Q-1, Q-7, and Q-8.
- Positive: the crates of IMEdge and opamp-fleet join without translation.
- Positive: the license constraint becomes a check that fails before a push.
- Positive: crates as the unit make the dependency direction of Q-4 visible in the manifests.
- Positive: Q-8 gets its measure for the SNMP adapter, and a crash found once stays fixed by a
  test that runs on every push.
- Positive: the fuzz targets build and pass clippy on every push, so the weekly run finds a bug,
  not a target that no longer compiles.
- Negative / trade-offs: Rust builds slowly, and a cold CI run pays for it until a cache is set
  up.
- Negative / trade-offs: the pinned version ages. Somebody must raise it on purpose.
- Negative / trade-offs: cargo-deny's advisory database changes without a commit. A new advisory
  can turn a push red that changed nothing in `Cargo.lock`.
- Negative / trade-offs: every build of the workspace compiles libFuzzer's C++ once per cache, and
  needs a C++ compiler. The runner image and the Dev Container have one.
- Negative / trade-offs: a second toolchain, the pinned nightly, ages too and runs only in the
  fuzz workflow.
- Negative / trade-offs: the fuzz workflow spends runner minutes every week. GitHub disables a
  schedule after 60 days without activity in a public repository.
- Negative / trade-offs: a run is not reproducible bit for bit. Two runs of the same commit may
  find different inputs.
- Follow-ups: the Dev Container needs the toolchain and cargo-deny, which the environment
  decides.
- Follow-ups: the CI job needs a cache for the target directory and the registry.
- Follow-ups: the locally changed async-snmp, which needs a git source or a vendored copy that
  `deny.toml` allows by name.
- Follow-ups: a target for each parser of a passive source, when it lands.

## Enforcement

- The tests of the golden path cite this ADR with `Verifies: OPS-rust-toolchain-gated-by-nuc`.
- `scripts/check-build.sh` fails on a formatting difference, a clippy warning, a failing build or
  test, and a license, advisory, ban, or source that `deny.toml` does not allow.
  With the ban of clause 8, it fails on any crate but `fuzz` that depends on
  `libfuzzer-sys`, directly or not.
- `scripts/test-check-build.sh` holds the steps of clause 4 and their order with a stub `cargo`,
  and cites this ADR with `Verifies: OPS-rust-toolchain-gated-by-nuc`. The golden path's tests
  still decide that the toolchain builds real code.
- nuc's rule `github/check-lists` holds the one job, the step that runs `nuc gate --ci`, and the
  required checks together. It fails on the fuzz workflow until `nuc.toml` names it under
  `not_gates`, which holds clause 13.
- nuc's rule `checks/declared` fails on a `[[check]]` table that no step of the CI job runs. The
  step that runs `nuc gate --ci` stands for every table, so the table of clause 6 runs in CI
  too. No check fails where the table is missing.
- The table of `nuc.toml` that runs `nuc sense action-refs --require major-tag` holds the form
  of the references of the fuzz workflow's actions. `.github/scripts/check-action-refs.sh`
  holds their owners.
- `.github/scripts/check-pins.sh` fails on two differences. The Rust version of
  `rust-toolchain.toml` differs from the one the Rust Feature of the Dev Container names. The
  version of cargo-deny differs between the Dev Container and the CI job. Its self-test cites this
  ADR.
- `Cargo.toml` decides clauses 3 and 5: every crate lives under `crates/`, and the workspace
  enables the three clippy lints.
- The replay test of each crate with a fuzz target cites this ADR and Q-8 with `Verifies:`. It
  holds clause 14 for every input committed.
- **Not mechanically decidable:** that `crates/fuzz` holds a target for every parser of device
  data. Nor that the fuzz workflow keeps its schedule, its budget, and its permission. No check
  reads which functions parse device data, and no check reads the fuzz workflow beyond its
  references. The reviewer holds clauses 10 and 11.
