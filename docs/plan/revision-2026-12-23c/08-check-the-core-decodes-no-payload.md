# Ticket: The architecture test holds that core-app decodes no payload

<!-- Filed by the design revision of 2026-12-23 (3). A check for a mistake a check would have
     caught. Evidence: must-fix 1 of the review of ticket 10 of snmp-discovery (#31): `core-app`
     decoded `collect.failure/1`, against ARC-protobuf-schemas clause 5, with prost made a normal
     dependency of it; a review round went to moving the reading into `mod-discovery`. -->

## What to build

ARC-protobuf-schemas clause 5 says: "Only a domain module may decode a payload, and only to
derive." Its *Enforcement* names no test of that clause. `core-app` keeps prost as an optional
dependency that its feature `contract` alone enables, and only the dev-dependencies of the
adapters of the repository enable that feature.

The architecture test in `crates/app/tests/architecture.rs` fails where `core-app` has prost as a
dependency that is not optional, or where a crate enables the feature `contract` of `core-app`
through a dependency of any kind but dev. The test cites the ADR with
`Verifies: ARC-protobuf-schemas`.

## Acceptance criteria

- [ ] Given the real workspace, when the architecture test runs, then it passes.
- [ ] Given a workspace in which `core-app` names prost as a normal dependency that is not
      optional, when the test reads it, then it fails and names `core-app` and prost.
- [ ] Given a workspace in which an adapter enables `core-app/contract` through a normal
      dependency, when the test reads it, then it fails and names the adapter.

## Read first

- Touches: `crates/app/tests/architecture.rs`
- ADRs: ARC-protobuf-schemas (clauses 5 and 8), ARC-ports-and-adapters.
- Pattern: the cases of `the_sound_workspace_passes` and the role rules in the same file.

## Blocked by

- None (can start immediately)

## Mode

unattended: a test of the manifests alone. The stop: two attempts that fail at a criterion, or a
change needed outside `crates/app/tests/`.
