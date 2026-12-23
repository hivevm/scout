# Ticket: Decide the seams of the collector: its role, the scan dispatch, and the reader

<!-- Filed by the design revision of 2026-12-23 (2). A shape the code has grown into that no ADR
     decides. Evidence: finding 11 of the review of ticket 08 of `snmp-discovery` and the *Doubts*
     of its hand-off, which noted the role of `collector` "for the next design revision"; the same
     review said that the tree holds no record of the credentials as a plain parameter. -->

## What to build

`crates/collector/` is neither core nor adapter: the architecture test admits it as
`Role::Other`, and its `Reader` is a port-like seam outside the core that `adapter-snmp` depends
on. ARC-ports-and-adapters leaves the shape of each port's signature to an ADR of its own, and none
decides that `ScanDispatch::dispatch` is synchronous, cannot fail, returns a `Batch`, and takes the
credentials as a parameter beside the job.

This ticket proposes that ADR through `propose-adr`, with the options the review named. The
maintainer decided on 2026-12-23 (revision questions, item 7) what it records: the shape as built,
with `collector` as a role of its own between the core and the protocol adapters. The ADR is
decided together with ticket 07 of `snmp-discovery` (the credential store), since the credential
parameter of the scan dispatch is shared by both. Once the
maintainer has decided, the doc comment of `Credential` in `crates/core-model/src/credential.rs`
("A job carries the credentials of its scope") says what the code does, as the overview now does.

## Acceptance criteria

- [ ] Given the proposed ADR, when the maintainer accepts or rejects it, then the architecture test
      and the overview name the role of `collector` by it: a role of its own between the core
      and the protocol adapters, in place of `Role::Other`.
- [ ] Given `crates/core-model/src/credential.rs`, when its doc comment is read, then it says that
      the scan dispatch takes the credentials beside a job.

## Read first

- Touches: `docs/adr/` (a new ADR), `crates/app/tests/architecture.rs`,
  `crates/collector/src/lib.rs`, `crates/core-app/src/ports.rs`,
  `crates/core-model/src/credential.rs`
- ADRs: ARC-ports-and-adapters, ARC-synchronous-core, API-failures-are-complete-lists.
- `docs/plan/snmp-discovery/07-credential-store.md`, which reviews the credential types. This
  ticket's ADR is decided together with it (revision questions, item 7).

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR, and credential code.
