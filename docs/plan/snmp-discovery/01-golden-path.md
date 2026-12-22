# Ticket: Golden path — an observation submitted, a device listed

## What to build

The tracer bullet. The workspace gets its first crates and the pattern every later ticket copies:
an adapter submits a batch with one `discovery.reachable/1` observation through the observation
intake, the core stores it through the repository port, and the inquiry lists one device with the
address as its weak identifier. A repository in memory stands behind the port. The architecture
test of ARC-ports-and-adapters runs from this ticket on.

Before the code, two ADRs through `propose-adr`, handed to the maintainer:

- the serialization format of observations and jobs: Protobuf, versioned per kind, only growing;
- whether the ports are async, and the runtime.

## Acceptance criteria

- [ ] Given an empty repository, when a batch with one `discovery.reachable/1` observation for
      192.0.2.10 in scope `lab` is submitted, then the inquiry lists one device in scope `lab`
      with that address, and the receipt names the stored observation.
- [ ] Given the same batch submitted twice, when the devices are listed, then there is still one
      device, and the repository reports no change for the second batch.
- [ ] Given an observation of a kind the core does not know, when it is submitted, then it is
      stored unchanged and listed by the repository, and no device is derived from it.
- [ ] Given the workspace, when `cargo test` runs, then the architecture test fails on a core
      crate that depends on an adapter, on a core crate against the order, on one `mod-*` crate
      on another, and on a crate off the allowlist; it passes on the real workspace.
- [ ] Given the observation envelope, when it is encoded and decoded, then every field survives,
      and an envelope of a later version of a kind decodes with its unknown fields kept.
- [ ] `docs/ARCHITECTURE.md` names the crates under Building blocks and this path as the golden
      path, and `docs/CONVENTIONS.md` holds its first convention.

## Read first

- Touches: `Cargo.toml`, `Cargo.lock`, `crates/core-model/`, `crates/core-app/`,
  `crates/adapter-memory/`, `crates/architecture-test/`, `docs/ARCHITECTURE.md`,
  `docs/CONVENTIONS.md`, `docs/adr/`
- Glossary: Observation, Observation kind, Subject, Identifier, Device, Scope, Source, Adapter,
  Core.
- The spec's sections *Observation envelope*, *Ports*, and *Device identity* (the weak rule only).
- Seam: the observation intake and the inquiry, with the memory repository.

## Blocked by

- None (can start immediately)

## Mode

with the human — it lays the golden path every ticket copies, and its two ADRs are the
maintainer's to accept. Stop after the ADRs are written and wait for their review before the code.
