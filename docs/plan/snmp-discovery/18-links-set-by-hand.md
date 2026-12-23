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

## State (2026-12-23, stopped at the ADR)

The session wrote
[ARC-hand-set-links-are-corrections](../../adr/ARC-hand-set-links-are-corrections.md), proposed,
and stopped before the code, as the *Mode* says. It amends neither
ARC-topology-derives-after-the-inventory nor the schema of `adapter-sqlite`. It adds to clause 7
of API-rest-on-axum-with-tokens that operate may set a link, without superseding it. No code,
schema, or test is written yet.

Questions for the maintainer, each with the recommendation the *Decision* follows. The ADR's
*Context* gives the alternatives in full.

1. **How an end names its device.** Recommended: by a device's identifier or alias, or a
   placeholder's identifier. The link ends at the device that holds it now, and a placeholder end
   moves to the device that later holds its identifier. An end nothing holds stays as named.
2. **How an end names its port.** Recommended: a `Port` of the kind's own, an interface index
   (0 for none) and a name, resolved against the device's interfaces as a reported port is.
3. **The subject and the latest correction.** Recommended: the subject holds both ends sorted, as
   `inventory.correction/1` does. The payload carries an `Action` with `ACTION_SET` alone, so a
   removal can be added within version 1.
4. **How a link set by hand wins at its ports.** Recommended: a derived link with the same ends
   joins its reports to the evidence. A derived link at either port to another end is not listed,
   its reports stay stored. Of two links set by hand at one port, the later counts. The cost: at a
   shared port, a link set by hand hides the other neighbours there.
5. **How a link shows it was set by hand.** Recommended: a new state `ByHand` (number 5 in
   SQLite, `by-hand` in the JSON), never turned stale by a silent device.
6. **The role and the refusals.** Recommended: operate and administer may set a link, read gets
   403. The adapter refuses with 422 a scope not defined and two equal ends. It does not check that
   an end exists, as for a merge.

Answers (2026-12-23): the maintainer answered all six questions as recommended (1a, 2a, 3a, 4a,
5a, 6a) and accepts the text of the ADR. Its status stays proposed in this branch; the dispatcher
flips it at the merge.

Next: the ADR's *Enforcement* lists the tests to write first; then the schema, the rule in
`mod-topology`, the state in both stores, and the endpoint.
