# Architecture Decision Records

This directory contains all Architecture Decision Records (ADRs) for this project. Accepted ADRs are
**binding** for humans and coding agents alike (see [`AGENTS.md`](../../AGENTS.md) in the repository
root). ADRs derive from the specification in [`docs/SPECIFICATION.md`](../SPECIFICATION.md).

## Mechanics

The rules live in three `NUC-` ADRs.
[NUC-decisions-are-proposed-then-accepted](NUC-decisions-are-proposed-then-accepted.md) decides
when an ADR is written, how it is developed, who flips its status, and that an accepted one is
immutable. [NUC-adrs-are-named-by-category](NUC-adrs-are-named-by-category.md) decides how it is
named, cited, superseded, and indexed. [NUC-base-is-fixed](NUC-base-is-fixed.md) decides the fixed
base. This section carries only the mechanics of the record;
the rules `docs/adr-` hold them.

- **File.** Copy [`template.md`](template.md) to `<CAT>-<slug>.md` and head it
  `# <CAT>-<slug>: <title>`, the category from the [list](#categories). The identifier follows
  [NUC-adrs-are-named-by-category §1](NUC-adrs-are-named-by-category.md).
- **Wording.** The *Decision* and the *Enforcement* follow the writing rule of
  [`AGENTS.md` §4](../../AGENTS.md#4-working-style).
- **Index.** The tables below follow
  [NUC-adrs-are-named-by-category §5](NUC-adrs-are-named-by-category.md). A row lets a reader
  route a change to the decisions that bind it without opening the file.
- **Supersession.** The successor's `Supersedes` field and the old ADR's status line
  `⚪ superseded by <CAT>-<slug>` name each other, as
  [NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md) says. One ADR that
  supersedes several shrinks the set an agent reads, while the old files stay until a
  normalization
  ([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)).
- **Normalization.** The rules are
  [NUC-decisions-are-proposed-then-accepted §8](NUC-decisions-are-proposed-then-accepted.md), and
  the order of work is the `normalize` skill, and `nuc remap` moves the references.
- **Citations.** What counts as a citation, and its form in Markdown, is
  [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md).

## Index

**The base:** the template's `NUC-` ADRs in this directory, each named with its blob in
[`NUC.blobs`](NUC.blobs), as `AGENTS.md` is. They bind like any ADR in force, and a project
extends or narrows a clause in an ADR of its own, never edits one
([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).

### Categories

The category of an identifier says what its decision is about
([NUC-adrs-are-named-by-category §2](NUC-adrs-are-named-by-category.md)). The fixed ones:

- **NUC** — the template's own ADRs, reserved to the template repository.
- **SEC** — security.
- **OPS** — build, release, deployment, and operation.
- **API** — interfaces the system offers and consumes, adapters among them.

The project's own follow here, each in the same form with one line on what it holds:

- **ARC** — the shape of the code: its parts and the direction of their dependencies.
- **DEV** — how the work is done: the agents, the review, and what runs unattended.

**Status legend:** 🟢 accepted · 🟡 proposed · 🔴 rejected · ⚪ superseded

### Binding

The decisions in force: accepted, and proposed ones that bind the work implementing them. This
is the table a session reads.

| ADR | Title | Applies to | Status |
|-----|-------|------------|--------|
| [API-devices-merge-by-identifier-strength](API-devices-merge-by-identifier-strength.md) | The inventory merges sightings into devices by the strength of their identifiers, and each device keeps the identifier it got when first seen | `crates/mod-inventory/`, `DeviceId`, `Device`, `Alias`, and `Merge` of `crates/core-model/`, the rating of identifiers in `crates/core-model/src/kinds.rs`, `schema/scout/inventory/correction/v1/`, the device filter by an identifier or an alias in the Repository port of `crates/core-app/` and its contract tests, the functions of `crates/core-model/` that decide what names no device and what a device's own list leaves out, their readers in `crates/mod-topology/` and `crates/mod-discovery/`, and the placeholders of `crates/mod-topology/` and `Placeholder` of `crates/core-model/` | 🟢 accepted |
| [API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md) | The inventory founds an endpoint from each MAC address the forwarding and resolution entries name that no device holds, and continues it from its earlier results once its device answers | `crates/mod-inventory/`, the identifier kinds and the rule of what names no device in `crates/core-model/src/kinds.rs`, the lookup of a device by its identifiers in `crates/core-model/`, `Device` of `crates/core-model/`, the device fields of `crates/adapter-sqlite/`, `crates/adapter-memory/`, and `crates/adapter-rest/` | 🟢 accepted |
| [API-forwarding-and-resolution-entries](API-forwarding-and-resolution-entries.md) | The SNMP reader sends each entry of a forwarding table and of a resolution table as one observation of the reporting device, a table read to its end a complete list | `schema/scout/topology/forwarding/v1/`, `schema/scout/net/resolution/v1/`, the kinds of `crates/core-model/src/kinds.rs`, the reading of BRIDGE-MIB, Q-BRIDGE-MIB, and IP-MIB in `crates/adapter-snmp/`, the agents of the simulator in `crates/adapter-snmp/src/simulator.rs`, the fuzz targets of those readings in `crates/fuzz/` | 🟢 accepted |
| [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md) | The REST adapter serves the inquiry and the corrections through axum, over rustls TLS or on loopback alone, to bearer tokens of one role each, stored as SHA-256 hashes | `crates/adapter-rest/`, the Inquiry port, the token port, and the `links` of the Repository port of `crates/core-app/`, the stores of tokens and scopes in `crates/adapter-memory/` and `crates/adapter-sqlite/`, the wiring of the server and the token command in `crates/app/`, `Cargo.toml`, `deny.toml`, the architecture test in `crates/app/tests/`, every crate that adds axum, axum-server, hyper, tower, rustls, or tokio-rustls | 🟢 accepted |
| [API-snmp-through-proto-snmp](API-snmp-through-proto-snmp.md) | The SNMP adapter alone uses proto-snmp of IMEdge, a git dependency pinned to a commit, with IMEdge's patched async-snmp named in the workspace's patch section | `crates/adapter-snmp/`, the `[patch.crates-io]` entry of `Cargo.toml`, the proto-snmp and async-snmp entries of `Cargo.lock`, `deny.toml`, `NOTICE`, the architecture test in `crates/app/tests/`, every crate that adds proto-snmp or async-snmp | 🟢 accepted |
| [API-subject-data-ends-after-absence](API-subject-data-ends-after-absence.md) | A subject's observations end once its last answer is older than the retention, and until then the order stored ranks its lists and the core derives each marked scope once per wave | `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port, the Repository port, the observation intake, `Core`, the derive input, the Deriver, and the steps of a run of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-*/`, `crates/mod-inventory/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the wiring of the repository, the prune, the derivation after it, and the start of `scout serve` in `crates/app/`, the tests of stale links and of the end of a subject in `crates/app/tests/`, every crate that adds rusqlite | 🟢 accepted |
| [ARC-collector-between-core-and-protocols](ARC-collector-between-core-and-protocols.md) | The collector is a role of its own between the core and the protocol adapters, behind a synchronous scan dispatch that cannot fail and takes the credentials beside the job | `crates/collector/`, the scan dispatch port of `crates/core-app/`, `Job` and the doc of `Credential` in `crates/core-model/`, `schema/scout/job/`, the protocol adapters that implement the reader, now `crates/adapter-snmp/`, the wiring of the collector in `crates/app/`, the roles of the architecture test in `crates/app/tests/` | 🟢 accepted |
| [ARC-forwarding-links-only-beyond-doubt](ARC-forwarding-links-only-beyond-doubt.md) | The topology derives a link from forwarding entries only where no neighbour protocol reports at its ports, from either side, and nothing is in doubt at either end, in the state derived, which never becomes confirmed | `crates/mod-topology/`, `State` and the ports of `crates/core-model/src/topology.rs`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the state in the link list of `crates/adapter-rest/`, the tests of links of forwarding entries in `crates/app/tests/` | 🟢 accepted |
| [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md) | A link set by hand is a `topology.correction/1` observation that the topology keeps over the links its reports derive at the same ports | `schema/scout/topology/correction/v1/`, `crates/core-model/`, `crates/mod-topology/`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the link endpoint of `crates/adapter-rest/`, the tests of links set by hand in `crates/app/tests/` | 🟢 accepted |
| [ARC-moves-kept-by-the-topology](ARC-moves-kept-by-the-topology.md) | The topology keeps each endpoint's latest location and its moves as results of its own, and the repository's prune drops a move older than a retention of its own | `crates/mod-topology/`, the locations and moves of `crates/core-model/src/topology.rs`, their tables and their prune in `crates/adapter-sqlite/` and their store in `crates/adapter-memory/`, the inquiry and the Repository port of `crates/core-app/` and its contract tests, the routes of locations and moves in `crates/adapter-rest/`, the setting `move_retention_days`, the wiring of the topology, and the prune in `crates/app/` | 🟢 accepted |
| [ARC-ports-and-adapters](ARC-ports-and-adapters.md) | A pure core of crates that names no technology, with adapters at the edges and every dependency pointing inward | `crates/`, `Cargo.toml`, every new crate and every dependency a crate adds | 🟢 accepted |
| [ARC-protobuf-schemas](ARC-protobuf-schemas.md) | Observations and jobs are Protobuf messages generated into core-model, and a stored payload keeps its bytes | `schema/`, `crates/core-model/`, the allowlist of the architecture test, every new observation kind and its version | 🟢 accepted |
| [ARC-synchronous-core](ARC-synchronous-core.md) | The ports of the core are synchronous, and tokio runs only in the adapters and the app | `crates/core-model/`, `crates/core-app/`, `crates/mod-*/`, the async adapters, `crates/app/`, every port signature | 🟢 accepted |
| [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md) | The topology is a deriver that reads the devices the inventory derived in the same unit of work, and its links are stored as results of their own rows | the derive input, `Derived`, and the Repository port of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the wiring of the derivers in `crates/app/` | 🟢 accepted |
| [DEV-agent-harness-of-three](DEV-agent-harness-of-three.md) | Claude Code works tickets in parallel under a cap of three, Opus implements and Fable reviews, and credential code is never worked unattended | every change made by a coding agent, the dispatch of tickets under docs/plan/, and every review | 🟢 accepted |
| [DEV-agents-merge-bound-green-branches](DEV-agents-merge-bound-green-branches.md) | Once a release of the template admits it, the dispatching session may push, open, merge, and delete a ticket's branch whose hand-off binds the head and whose checks are green, without an instruction per action | every push, pull request, merge, and deletion of a remote branch by a coding agent, the dispatching session of the harness ADR, the hand-off commit of a ticket's branch, `nuc sense review-binding` | 🟡 proposed |
| [OPS-dev-container-with-nuc](OPS-dev-container-with-nuc.md) | The nuc-checked Dev Container stays on the template's base image, gains Rust by its Feature and cargo-deny by cargo install, and reaches no container engine | `.devcontainer/`, the toolchain steps of `.github/workflows/checks.yml`, `.github/scripts/check-pins.sh` | 🟢 accepted |
| [OPS-mutants-as-declared-sensor](OPS-mutants-as-declared-sensor.md) | A sensor that nuc.toml declares runs cargo-mutants on the lines a branch changes, so that a test seen to fail is shown, not claimed | `.devcontainer/devcontainer.json`, the toolchain steps of `.github/workflows/checks.yml`, the `[[check]]` tables of `nuc.toml` that run the sensor and its self-test, `scripts/report-mutants.sh` and its self-test `scripts/test-report-mutants.sh`, `.github/scripts/check-pins.sh`, the *Proof* of a hand-off that changes the crates | 🟢 accepted |
| [OPS-rust-toolchain-gated-by-nuc](OPS-rust-toolchain-gated-by-nuc.md) | Rust 1.100 in one Cargo workspace, gated through nuc by clippy, rustfmt, the tests, and cargo-deny, and fuzzed weekly by cargo-fuzz | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/`, `scripts/check-build.sh`, the `[[check]]` table of `nuc.toml` that runs it, `.github/workflows/checks.yml`, `.github/workflows/fuzz.yml`, the `not_gates` entry of `nuc.toml`, the README's Build, Test & Run section, `.github/scripts/check-pins.sh` | 🟢 accepted |
| [SEC-action-references-by-nuc-sense](SEC-action-references-by-nuc-sense.md) | The workflows reference the actions of GitHub and of hivevm by their major version tag, raised by Dependabot, and a check holds it through nuc's sensor | `.github/workflows/`, `.github/dependabot.yml`, `.github/scripts/check-action-refs.sh`, `nuc.toml` | 🟢 accepted |
| [SEC-credentials-sealed-in-sqlite](SEC-credentials-sealed-in-sqlite.md) | SNMP credentials are sealed by XChaCha20-Poly1305 under a key file of the server, kept in the SQLite database, written only by an administrator, and never returned | `crates/adapter-secrets-file/`, the Sealer port and the credential store of `crates/core-app/`, `Secret` and `Credential` of `crates/core-model/`, the stores of credentials in `crates/adapter-memory/` and `crates/adapter-sqlite/`, the credential routes of `crates/adapter-rest/`, the discarding of the client in `crates/adapter-snmp/`, the key file, the key command, and the wiring in `crates/app/`, the allowlist of the architecture test, `Cargo.toml`, `deny.toml`, every crate that adds chacha20poly1305 or zeroize | 🟢 accepted |
| [SEC-secret-scan-as-declared-check](SEC-secret-scan-as-declared-check.md) | gitleaks scans every push beside GitHub's push protection as a check nuc.toml declares, and recorded device data is committed without its credentials | every commit, `.gitleaks.toml`, `scripts/check-secrets.sh`, the `[[check]]` table of `nuc.toml` that runs it, recorded device data under crates/, `.devcontainer/devcontainer.json`, `.github/workflows/checks.yml`, `.github/scripts/check-pins.sh` | 🟢 accepted |

### Superseded and rejected

The record of what was decided against or replaced: read one when a change touches what it
governed, to learn why the current decision stands. A row moves here in the change that
flips its status.

| ADR | Title | Applies to | Status |
|-----|-------|------------|--------|
| [API-derive-per-wave](API-derive-per-wave.md) | The repository commits each batch of a run without its derivation and marks its scope, and the core derives each marked scope once per wave, from its observations and its modules' earlier results | `crates/adapter-sqlite/`, the Repository port, the observation intake, `Core`, the derive input, and the Deriver of `crates/core-app/` and its contract tests, the steps of a run in `crates/core-app/`, `crates/adapter-memory/`, `crates/mod-*/`, the wiring of the repository and the start of `scout serve` in `crates/app/`, every crate that adds rusqlite | ⚪ superseded by API-subject-data-ends-after-absence |
| [API-endpoints-by-learned-mac](API-endpoints-by-learned-mac.md) | The inventory founds an endpoint from each MAC address the forwarding and resolution entries name that no device holds, known by that MAC address as a weak identifier | `crates/mod-inventory/`, the identifier kinds and the rule of what names no device in `crates/core-model/src/kinds.rs`, the lookup of a device by its identifiers in `crates/core-model/`, `Device` of `crates/core-model/`, the device fields of `crates/adapter-sqlite/`, `crates/adapter-memory/`, and `crates/adapter-rest/` | ⚪ superseded by API-endpoints-continued-by-their-device |
| [API-failures-are-complete-lists](API-failures-are-complete-lists.md) | Each query sends its failures as one complete list under the asked address, with a field whether the target answered, and the topology counts silence from these lists alone | `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port of `crates/core-app/`, `crates/core-model/`, `crates/mod-topology/`, the tests of stale links in `crates/app/tests/` | ⚪ superseded by API-lists-in-force-by-order |
| [API-lists-in-force-by-order](API-lists-in-force-by-order.md) | The order stored decides which list of a key is the latest, for every list, and one function of core-model selects the lists in force | `schema/scout/collect/failure/v1/`, `crates/collector/`, `crates/adapter-snmp/`, the scan dispatch port of `crates/core-app/`, the Repository port of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-inventory/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the tests of stale links in `crates/app/tests/` | ⚪ superseded by API-subject-data-ends-after-absence |
| [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md) | The repository is SQLite through rusqlite, bundled and synchronous, with one writer that commits each batch with its derived results in one transaction | `crates/adapter-sqlite/`, the Repository port of `crates/core-app/`, `crates/adapter-memory/`, the wiring of the repository in `crates/app/`, every crate that adds rusqlite | ⚪ superseded by API-derive-per-wave |
| [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md) | Each domain module derives from the observations of a scope and its own earlier results there, which the repository keeps as state | the derive input and the Deriver of `crates/core-app/`, the Repository port of `crates/core-app/` and its contract tests, `crates/adapter-memory/`, `crates/adapter-sqlite/`, `crates/mod-*/` | ⚪ superseded by API-derive-per-wave |
| [ARC-links-derived-from-forwarding-tables](ARC-links-derived-from-forwarding-tables.md) | The topology derives a link from forwarding entries only where no neighbour protocol reports at its ports and nothing is in doubt, in the state derived, which never becomes confirmed | `crates/mod-topology/`, `State` and the ports of `crates/core-model/src/topology.rs`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the state in the link list of `crates/adapter-rest/`, the tests of derived links in `crates/app/tests/` | ⚪ superseded by ARC-forwarding-links-only-beyond-doubt |
| [DEV-agent-harness](DEV-agent-harness.md) | Claude Code works tickets in parallel under a cap of two, Opus implements and Fable reviews, and credential code is never worked unattended | every change made by a coding agent, the dispatch of tickets under docs/plan/, and every review | ⚪ superseded by DEV-agent-harness-of-three |
| [OPS-dev-container](OPS-dev-container.md) | The Dev Container stays on the template's base image, gains Rust by its Feature and cargo-deny by cargo install, and reaches no container engine | `.devcontainer/`, the toolchain steps of `.github/workflows/checks.yml`, `scripts/host/github/check-pins.sh` | ⚪ superseded by OPS-dev-container-with-nuc |
| [OPS-mutants-on-the-diff](OPS-mutants-on-the-diff.md) | A sensor runs cargo-mutants on the lines a branch changes, so that a test seen to fail is shown, not claimed | `.devcontainer/devcontainer.json`, the toolchain steps of `.github/workflows/checks.yml`, `scripts/check-all.sh` where it runs the sensor, the sensor of the Rust workspace under `scripts/` and its self-test, `scripts/host/github/check-pins.sh`, the *Proof* of a hand-off that changes the crates | ⚪ superseded by OPS-mutants-as-declared-sensor |
| [OPS-rust-toolchain](OPS-rust-toolchain.md) | Rust 1.100 in one Cargo workspace, gated by clippy, rustfmt, the tests, and cargo-deny | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/`, `scripts/check-build.sh`, `.github/workflows/checks.yml`, the README's Build, Test & Run section, `scripts/host/github/check-pins.sh` | ⚪ superseded by OPS-rust-toolchain-with-fuzzing |
| [OPS-rust-toolchain-with-fuzzing](OPS-rust-toolchain-with-fuzzing.md) | Rust 1.100 in one Cargo workspace, gated by clippy, rustfmt, the tests, and cargo-deny, and fuzzed weekly by cargo-fuzz | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `crates/`, `scripts/check-build.sh`, `.github/workflows/checks.yml`, `.github/workflows/fuzz.yml`, the `# Not a gate:` line of `scripts/check-all.sh`, the README's Build, Test & Run section, `scripts/host/github/check-pins.sh` | ⚪ superseded by OPS-rust-toolchain-gated-by-nuc |
| [SEC-action-references](SEC-action-references.md) | The workflows reference the actions of GitHub and of hivevm by their major version tag, raised by Dependabot | `.github/workflows/`, `.github/dependabot.yml`, `scripts/host/github/check-action-refs.sh` | ⚪ superseded by SEC-action-references-by-nuc-sense |
| [SEC-secret-scanning](SEC-secret-scanning.md) | gitleaks scans every push beside GitHub's push protection, and recorded device data is committed without its credentials | every commit, `.gitleaks.toml`, `scripts/check-secrets.sh`, recorded device data under crates/, `.devcontainer/devcontainer.json`, `.github/workflows/checks.yml`, `scripts/host/github/check-pins.sh` | ⚪ superseded by SEC-secret-scan-as-declared-check |
