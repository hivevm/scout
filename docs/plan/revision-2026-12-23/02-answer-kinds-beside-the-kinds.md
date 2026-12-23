# Ticket: Declare which kinds answer for a device where the kinds are declared

<!-- Filed by the design revision of 2026-12-23. Finding: knowledge of core-model held in a
     domain module, kept in step by a comment. Evidence: finding 6 of the third review of ticket
     04 of snmp-discovery, and the reworks c3c9c9f, 3f2200d, and b055284, two of them docs only,
     that moved the rule about the list ANSWERS of mod-topology twice. -->

## What to build

`mod-topology` decides whether a device is silent by `ANSWERS` in `crates/mod-topology/src/lib.rs`:
the observation kinds a query of a device delivers. That list repeats kinds of
`crates/core-model/src/kinds.rs`, and only a doc comment there says that a new kind a query
delivers belongs in it. A kind added by ticket 08 or 09 of `snmp-discovery` and missed there
leaves a device that answers only with it reported as silent, and its links stale.

Declare with each kind of `core_model::kinds` whether a query of a device delivers it, and give
`core-model` the list. `mod-topology` reads it from there. A test of `core-model` fails on a kind
that declares neither.

## Acceptance criteria

- [ ] Given `core_model::kinds`, when a kind is declared, then it states whether a query of a
      device delivers it, and a test of `core-model` fails on a kind that states neither.
- [ ] Given the suite of `crates/mod-topology/tests/` as it stands, when `mod-topology` reads the
      list from `core-model`, then it passes without a changed test.
- [ ] Given the tree, when `grep -n "ANSWERS" crates/mod-*/src/` runs, then it finds nothing.

## Read first

- Touches: `crates/core-model/src/kinds.rs`, `crates/mod-topology/src/lib.rs`
- ADRs: ARC-protobuf-schemas, [ARC-ports-and-adapters §10](../../adr/ARC-ports-and-adapters.md).
- Glossary: Observation, Kind, Stale.
- The doc comment of `silent` in `crates/mod-topology/src/lib.rs`.

## Blocked by

- docs/plan/snmp-discovery/16-topology-links-stored.md

## Mode

unattended

- A test decides it: the new test of `core-model` and the suite of `mod-topology` as it stands.
- Its scope is `core-model`'s kinds and one function of `mod-topology`; a wrong result costs one
  revert.
- It touches no credential code (DEV-agent-harness-of-three).
- A wrong result shows as a failing test of `mod-topology`.
- Stop: when a kind is unclear, such as one a source sends of a device it did not query, the
  session stops, writes the kind here, and hands off.
