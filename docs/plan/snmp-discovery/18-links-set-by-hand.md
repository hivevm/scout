# Ticket: A link set by hand, kept across derivations

## What to build

An operator sets a link by hand through the API: two ends, each a device or a placeholder and a
port, in one scope. The API writes it as an observation of a new kind, `topology.correction/1`.
`mod-topology` reads it as input of every derivation and keeps the link it names over what the
reports derive, marked as set by hand, with the correction as its evidence. The latest correction
of the same two ends counts. The maintainer chose this form on 2026-12-23 (questions 6a and 7b of
ticket 06). Removing a link by hand is not part of this ticket; it stands in the backlog.

## Acceptance criteria

- [ ] Given an operator's token, when it sets a link by hand, then the link is listed as set by
      hand, with its correction as evidence.
- [ ] Given a link set by hand, when a later run derives the links of its scope anew, then the
      link set by hand is still listed, and still marked as set by hand.
- [ ] Given a link set by hand between two ends whose reports derive another link at the same
      port, then the link set by hand wins at that port.
- [ ] Given a reader's token, when it sets a link by hand, then it is refused with 403.

## Read first

- Touches: `schema/scout/topology/correction/v1/`, `crates/core-model/`, `crates/mod-topology/`,
  `crates/adapter-rest/`, `docs/adr/`
- Glossary: Link, Evidence, Placeholder, Scope.
- ARC-topology-derives-after-the-inventory (the derive input of the links); ARC-protobuf-schemas
  (a new kind); API-rest-on-axum-with-tokens, its question 6.
- `inventory.correction/1` and its rule in `mod-inventory`, the pattern this kind copies.
- Seam: the core fed with observations through the repository contract for the rule; HTTP requests
  against the wired application for the endpoint.

## Blocked by

- docs/plan/snmp-discovery/06-rest-api.md

## Mode

unattended —
- a test decides each criterion;
- the scope is one kind, one rule of one domain module, and one endpoint; a wrong result costs
  one revert;
- it touches no credential code and fits under the cap of two;
- a lost link shows in the tests of the derivation, run against both adapters;
- stop: the ADR on the kind and its rule, which may amend
  ARC-topology-derives-after-the-inventory, is written and waits for the maintainer before the
  code; past three failing attempts at one criterion, the session writes its state here and hands
  off.
