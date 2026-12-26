# Scout Discovery

[![Checks](https://github.com/hivevm/scout/actions/workflows/checks.yml/badge.svg)](https://github.com/hivevm/scout/actions/workflows/checks.yml)
[![Release](https://img.shields.io/github/v/release/hivevm/scout)](https://github.com/hivevm/scout/releases/latest)
[![License](https://img.shields.io/github/license/hivevm/scout)](LICENSE)

**Scout Discovery** finds the devices of a network, records their inventory and the links
between them, and works out which communication the network allows. It is built **with coding
agents**, driven by a written **specification**
([`docs/SPECIFICATION.md`](docs/SPECIFICATION.md)) and **Architecture Decision Records**
([`docs/adr/`](docs/adr/)).

> For agent instructions, see [`AGENTS.md`](AGENTS.md), the single source of truth for all coding
> agents.

> [!NOTE]
> **This project still carries its template setup.** The one-time steps that turn the scaffold
> into your own project are in [`TEMPLATE-SETUP.md`](TEMPLATE-SETUP.md); ask your agent to run the
> `setup-project` skill to be walked through them, one question at a time. Once you are through
> them, `.agents/skills/setup-project/setup.sh --close` removes that file and this note.

## Overview

Scout Discovery is for security teams. It replaces scattered discovery, inventory, and topology
tools with one memory-safe solution that tells them what they have and what may talk to what:

- **Discovery:** it searches the allowed address ranges of a scope, follows neighbours, and
  identifies vendor, model, and type.
- **Inventory:** it records network devices and hosts, and tracks endpoints as they move.
- **Topology:** it derives links from LLDP, CDP, FDP, EDP, MAC and ARP tables, VLANs, STP, OSPF,
  and BGP, each with its evidence.
- **Allowed communication:** it reads firewall rules, NAT, and ACLs, and answers whether a source
  may reach a destination: allowed, denied, or unknown, never "allowed" on missing data.

Collectors near the network segments query the devices and deliver observations to one server,
which offers everything through an API. Written in Rust, released under Apache-2.0. The full
problem statement and goals live in [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md), the
vocabulary in [`docs/GLOSSARY.md`](docs/GLOSSARY.md).

## Prerequisites

- [VS Code](https://code.visualstudio.com/) with the
  [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
  extension, or any DevContainer-compatible IDE
- Docker / Podman (rootless) available on the host
- Outside the Dev Container: bash 4.4 or later for the template's scripts and their self-tests
  ([NUC-checks-run-by-nuc §6](docs/adr/NUC-checks-run-by-nuc.md)), which macOS does not ship, and
  [`nuc`](https://github.com/hivevm/nuc-tools/releases) for the git hooks
  ([NUC-hooks-run-nuc](docs/adr/NUC-hooks-run-nuc.md))

## Getting Started

> Setting the project up for the first time? Create the repository from the template, with
> **Use this template** on GitHub or with
> `gh repo create <owner>/<name> --template hivevm/nuc --public --clone`. A private repository
> needs a paid GitHub plan for the rulesets of
> [Repository settings](CONTRIBUTING.md#repository-settings).
> The one-time steps are in [`TEMPLATE-SETUP.md`](TEMPLATE-SETUP.md), on a host other than GitHub
> with its section *Another host*; the close of the setup
> removes this paragraph with that file.

1. Open the repository in VS Code and choose **Reopen in Container**. The Dev Container and the
   preconfigured agent extensions build automatically, and the container enables the repository's
   git hooks with the merge settings they rely on ([Git hooks](CONTRIBUTING.md#git-hooks)). Working
   outside the container? Run the commands listed there yourself, once per clone.
2. Authenticate your coding agent inside the container (for Claude Code: `claude login`).
3. Start working with the agent. Drive the work from the specification and the ADRs.

## Build, Test & Run

The toolchain is Rust in one Cargo workspace, pinned by `rust-toolchain.toml`
([OPS-rust-toolchain-with-fuzzing](docs/adr/OPS-rust-toolchain-with-fuzzing.md)). The Dev
Container installs it with cargo-deny, cargo-mutants, and gitleaks
([OPS-dev-container](docs/adr/OPS-dev-container.md)).
[`scripts/check-build.sh`](scripts/check-build.sh) runs all of the steps below that
`nuc gate`, the git hooks, and CI hold a change to.

- **Build:** `cargo build --workspace --locked`
- **Test:** `cargo test --workspace --locked`
- **Lint:** `scripts/check-build.sh`, which runs rustfmt, clippy with warnings as errors, and
  cargo-deny with the build and the tests
- **Run:** `cargo run -p app -- serve --config <file>`, after `key create <path>` and
  `token create administer <name> --database <path>` of the same binary; the file names the
  database, the key file, the listen address, and the state directory of the collector, as
  `crates/app/src/serve.rs` describes
- **Fuzz:** `cargo +<the nightly that .github/workflows/fuzz.yml pins> fuzz run --fuzz-dir
  crates/fuzz <target>`, which that weekly workflow runs for each target
  ([OPS-rust-toolchain-with-fuzzing](docs/adr/OPS-rust-toolchain-with-fuzzing.md)); the nightly
  and the cargo-fuzz it pins are installed by hand
- **Mutants:** `scripts/report-mutants.sh --by-hand`, which runs cargo-mutants on the lines the
  branch changes under `crates/` and lists each mutant no test catches, within a bound of
  `MUTANTS_BOUND_SECONDS` seconds, 1200 by default, and appends its report to the file
  `MUTANTS_REPORT_FILE` names where `MUTANTS_REPORT_ROOT` names the work tree it reads; CI runs
  it on every pull request and puts that report on the job summary, and a hand-off of a change to
  the crates states its counts
  ([OPS-mutants-on-the-diff](docs/adr/OPS-mutants-on-the-diff.md))

## Usage

`scout serve --config <path>` starts the server, which discovers by SNMP and serves the
network-device inventory and the links from LLDP and CDP through its REST API. The module comment
of [`crates/app/src/serve.rs`](crates/app/src/serve.rs) describes the configuration file, and
that of [`crates/app/src/main.rs`](crates/app/src/main.rs) the commands that make the key file
the server needs and the tokens its clients send. The routes of the API, each with the role it
needs, stand in `ROUTES` of
[`crates/adapter-rest/src/routes.rs`](crates/adapter-rest/src/routes.rs).

## Template

- **Template release:** v0.16.0 — the release of [NUC](https://github.com/hivevm/nuc) this
  repository carries; a project moves the line when it takes up a later one
  ([NUC-releases-are-semver-tags §5](docs/adr/NUC-releases-are-semver-tags.md)).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the workflow (specification- and ADR-driven, small
reviewable changes), the project layout, the Dev Container, the coding agents, the git hooks, the
integration branches, and the repository settings, and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
for the community standards we expect of everyone taking part. Security issues: please follow
[`SECURITY.md`](SECURITY.md) instead of opening a public issue.

## License

Released under the Apache License, Version 2.0. See [`LICENSE`](LICENSE) and
[`NOTICE`](NOTICE).
