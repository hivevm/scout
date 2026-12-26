# OPS-dev-container-with-nuc: The nuc-checked Dev Container stays on the template's base image, gains Rust by its Feature and cargo-deny by cargo install, and reaches no container engine

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `.devcontainer/`, the toolchain steps of `.github/workflows/checks.yml`, `.github/scripts/check-pins.sh`
- **Supersedes:** [OPS-dev-container](OPS-dev-container.md)
- **Extends:** NUC-container-hides-host-daemon §1

## Context

This ADR carries over every clause of [OPS-dev-container](OPS-dev-container.md). Clauses 1 to 8
keep their numbers. It changes only what the runner of v0.14.3 decided and the paths that move
with the take-up of template v0.16.0:

- Clause 6: the CI job installs cargo-deny before the step that runs `nuc gate --ci`, in place of
  the step that called the runner.
- The *Enforcement* names nuc's rules `devcontainer/` in place of the template's script that
  checked the Dev Container, and the pin check at `.github/scripts/check-pins.sh`.

Template v0.15.0 removed the runner and the template's scripts of checks, and this project
takes up v0.16.0 from v0.14.3. `nuc` runs the template's checks from the list it carries, the
rules of the Dev Container among them.

The maintainer and the coding agents work in the Dev Container the template ships: the base
image `mcr.microsoft.com/devcontainers/base:debian` with the Features `github-cli` and `nuc`,
both locked in `.devcontainer/devcontainer-lock.json`.
[NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md) binds it: no host socket,
Features by their major version tag and locked, a mount path of its own, and the git settings at
every start. It leaves the base image, the toolchain, and container access to the project.

[OPS-rust-toolchain-gated-by-nuc](OPS-rust-toolchain-gated-by-nuc.md) asks for Rust 1.100,
pinned by `rust-toolchain.toml`, with rustfmt, clippy, and cargo-deny on every push. The
template's container has none of them. [DEV-agent-harness-of-three](DEV-agent-harness-of-three.md)
runs several sessions at once in worktrees under `.scratch/` in the one container. Each of them
needs the same toolchain.

The quality goals that weigh on the environment:

- **Q-6**: the domain suite runs without a network, so it needs no service beside it.
- **Q-5**: the load test runs 50,000 simulated devices. A simulator inside the test process or
  beside it as a binary serves that without a container.
- **Q-1**: the container holds the agents and their permissions. An engine inside it, or the
  host's, would widen what an agent can reach.

The first slice asks that SNMP v2c and v3 work against a simulator and at least one real device.
A real device is reached over the network from the container. No container is needed for either.

The maintainer chose the Rust Feature, cargo-deny installed by `cargo install --locked`, and no
container access.

## Decision

We will keep the template's base image, add Rust by its Feature and cargo-deny by
`cargo install --locked`, and give the work no access to a container engine.

1. The definition must reference the Rust Feature as `ghcr.io/devcontainers/features/rust:1`.
2. The Rust Feature must use the profile `minimal`.
3. `.devcontainer/devcontainer-lock.json` must lock the Rust Feature beside the other Features.
4. `rust-toolchain.toml` must decide the Rust version. The Rust Feature must name the same
   version, since the Feature's option to install none skips rustup as well.
5. The container must install cargo-deny once at its creation by
   `cargo install --locked cargo-deny --version <pinned>`, with a version pinned in
   `.devcontainer/devcontainer.json`.
6. The CI job must install cargo-deny by the same command and the same version, before the step
   that runs `nuc gate --ci`.
7. The definition must not add a container engine, a Compose file, or a Feature that reaches an
   engine.
8. A simulator of devices must run inside a test process or as a binary of the workspace, not as a
   container.

**Out of scope:**

- How the CI job caches the Cargo registry and the target directory.
- Tools for mutation testing and fuzzing, which join with their scheduled workflow.
- An environment outside the Dev Container. A contributor who works on the host installs the same
  versions by hand.
- How the system itself is packaged and deployed, for the server and the collectors.

## Latitude

- The pinned version of cargo-deny. A raise is a commit that changes the definition and the CI job
  together, and it needs no ADR.
- The version of the Rust Feature within its major version. Dependabot raises it, and the lock
  moves with it.
- [Container access](../../.agents/skills/propose-adr/concepts/container-access.md) beyond none.
  A Compose service or an engine inside joins by an ADR that supersedes this one.

## Alternatives considered

- **A Dockerfile of our own** — Debian with rustup and cargo-deny baked into the image. It builds
  faster after the first time, but the project then maintains an image, and Dependabot no longer
  raises the Rust Feature.
- **rustup by `curl | sh` in `postCreateCommand`** — no Feature to lock. It runs an unpinned
  script from the network at every creation.
- **A prebuilt cargo-deny binary from its releases** — faster than a build. The script must then
  pin a checksum per release and per platform, and a raise touches more lines.
- **Compose with an SNMP simulator** — a fixed service beside the workspace container. The
  simulator of the load test must answer for 50,000 devices with our own recorded data, which a
  binary of the workspace serves as well, without a second container.
- **An engine inside the container** — tests start containers themselves. The Docker-in-Docker
  Feature runs the container privileged, which widens what the agents of the harness reach.

## Sources / Prior art

- The Rust Feature of the Dev Containers project, read on 2026-12-22 —
  <https://github.com/devcontainers/features/tree/main/src/rust>: version 1.6.1, with the options
  `version`, `profile`, `components`, and `targets`.
- cargo-deny on crates.io, read on 2026-12-22 — <https://crates.io/crates/cargo-deny>: 0.22.3 as
  the newest stable version.
- The rustup toolchain file —
  <https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file>: rustup installs the
  pinned channel and its components on first use.
- The catalogue entry for
  [container access](../../.agents/skills/propose-adr/concepts/container-access.md).
- The rules `devcontainer/lock` and `devcontainer/socket` of nuc 0.13.0, read on 2026-12-26 by
  `nuc explain`: each Feature by its major version tag alone and locked, and no host socket.

## Consequences

- Positive: the container, a worktree, and CI build with the same Rust, because
  `rust-toolchain.toml` decides it and a check holds the Feature to it.
- Positive: no engine is in reach of an agent, so the harness's permission mode `auto` acts on the
  workspace alone.
- Positive: Dependabot raises the Rust Feature as it raises the other Features.
- Negative / trade-offs: `cargo install` builds cargo-deny from source. That costs minutes at the
  creation of the container and in a CI run without a cache.
- Negative / trade-offs: the first build in a fresh container downloads the pinned toolchain.
- Negative / trade-offs: a test against a real device depends on the network the container
  reaches. CI reaches no real device, so that test runs by hand.
- Follow-ups: the cache of the CI job.
- Follow-ups: whether the test runner and any file watcher must be told to leave `.scratch/`
  out. Cargo reads only the members of the workspace, so it does not walk `.scratch/`.

## Enforcement

- nuc's rules `devcontainer/lock` and `devcontainer/socket` hold the clauses of
  [NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md) for the new Feature: its
  major version tag, its entry in the lock, and no host socket.
- `.github/scripts/check-pins.sh` fails when the Feature's Rust version differs from
  `rust-toolchain.toml`, and when the version of cargo-deny differs between the Dev Container and
  the CI job. Its self-test cites this ADR with `Verifies: OPS-dev-container-with-nuc`.
- Before the acceptance of this ADR, the container builds with the Feature, and `nuc gate` passes
  inside it, together with the check above.

**Not mechanically decidable:** that no test starts a container and that a simulator stays in a
process or a binary. No check of the template reads what a test starts at run time, so review
decides it.
