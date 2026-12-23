# ARC-hand-set-links-are-corrections: A link set by hand is a `topology.correction/1` observation that the topology keeps over the links its reports derive at the same ports

- **Status:** 🟡 proposed
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `schema/scout/topology/correction/v1/`, `crates/core-model/`, `crates/mod-topology/`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the link endpoint of `crates/adapter-rest/`, the tests of links set by hand in `crates/app/tests/`

## Context

Ticket 18 of snmp-discovery lets an operator set a link by hand through the API. Its *Mode* stops
at this ADR before the code. The maintainer chose the form on 2026-12-23, in questions 6a and 7b
of [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md):

- a new observation kind `topology.correction/1` names two ends, each a device or placeholder and
  a port, of one scope;
- the API writes it as an observation;
- `mod-topology` keeps the link it names over what the reports derive, marked as set by hand, with
  the correction as its evidence;
- the latest correction of the same two ends counts;
- removing a link by hand stays in the backlog.

That ADR leaves the link set by hand out of its scope. It says this ADR may add the setting of a
link to the operate role of its clause 7.
[ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md) leaves it
out of scope as well.

The forces:

- **G-13**: a link, a merge, or a split set by hand is kept over every later discovery.
- **G-8** and **Q-3**: a link names its evidence. A link set by hand names the correction.
- **G-16** and **Q-7**: every action through the API, each bound to a role.
- **Q-4**: no protocol name in the core. A correction names no protocol.
- **Q-6**: the rule stays testable from generated observations and devices, against both
  adapters.
- [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md): a domain module derives from its input
  alone. The store must not merge links of its own.
- `inventory.correction/1` is the pattern. Its subject holds both sides, sorted, so a later
  correction of the same sides replaces the earlier one. The REST adapter writes it with an
  observation identifier of its own as its run, and refuses a scope not defined with 422.
- Pruning keeps, per key of scope, subject, and kind, at least the last row. A correction whose
  subject is its two ends thus outlasts the retention as long as it is the latest of those ends.
- The core derives a scope from all its stored observations. `mod-topology` already sees a
  correction and skips its kind. No change of the derive input is needed.
- A device keeps its identifier for good. A device merged into another becomes its alias. A
  placeholder's identifier is the kind and value of its best identifier, joined by `:`.
- `adapter-sqlite` stores a link's state as a number in its row. A new state is a new number and
  needs no schema version.

This decision adds an observation kind, which is costly to reverse once corrections are stored.
It also adds a rule to the topology that a reader could take for a breach of G-17, since a derived
link turns invisible.

### Questions for the maintainer

The maintainer was not in the session that wrote this proposal. Each question names the
alternatives and the recommendation. The *Decision* below follows the recommendations, and the
answers revise it.

1. **How an end names its device.**
   - (a) By the identifier of a device or of one of its aliases, or by the identifier of a
     placeholder. `mod-topology` ends the link at the device that holds that identifier now. A
     placeholder end goes to the device that holds the identifier its own identifier names, once
     one does. An end that nothing holds stays as named.
   - (b) By identifiers such as an address or a serial number, as `inventory.correction/1` names
     a side. An address moves between devices, so the end would move with it.
   - **Recommended: (a).** A device's identifier is kept for good, and an alias follows a merge.
     A placeholder that is queried later keeps the link, as a reported link does
     ([ARC-topology-derives-after-the-inventory §2](ARC-topology-derives-after-the-inventory.md)).
2. **How an end names its port.**
   - (a) A message `Port` of the kind's own: `uint32 interface`, the interface index, 0 for none,
     and `string name`. `mod-topology` resolves an index to the interface of the device, and a
     name to the interface of that name. A port that resolves to none keeps its name, as a
     reported port does.
   - (b) The `Port` of `topology.neighbor/1`, imported. It carries a type of identifier and a
     local number that only a report needs, and ties the two kinds' versions together.
   - **Recommended: (a).** An interface index is never 0 in the interface table, so 0 is free to
     mean none.
3. **The subject, and what counts as the latest.**
   - (a) The subject holds both ends, each as two identifiers: `device` or `placeholder` with its
     identifier, then `interface` with the index or `port` with the name. The end whose items sort
     first is the first end. The latest correction of a subject counts, by time and then by
     identifier, as in `mod-inventory`. The payload carries an `Action` with the one value
     `ACTION_SET`, so that a removal can add a value within version 1.
   - (b) The same subject without an action. A removal would then need a field whose absence
     means set, or a new version.
   - **Recommended: (a).** It is the pattern of `inventory.correction/1`. Pruning keeps the latest
     correction of each two ends, since its subject is its key.
4. **How a link set by hand wins at its ports.**
   - (a) A derived link with the same two ends becomes the link set by hand: its reports join the
     correction in its evidence. A derived link at either port of a link set by hand, to another
     end, is not listed. Its reports stay stored. Of two links set by hand that share a port, the
     later one counts, and the earlier is not listed.
   - (b) As (a), but a derived link at the same port is listed in the state conflict. The
     criterion that the link set by hand wins at that port would then hold only by its state.
   - (c) Only a derived link with the same two ends is joined. Every other link stays listed as
     derived. This fails the third criterion of the ticket.
   - **Recommended: (a).** The operator's word wins at a port, and a link moved by hand moves
     without a removal. The cost: at a shared port, such as one with a hub behind it, one link set
     by hand hides the other neighbours there. The port list still marks the port shared, and the
     placeholders of the hidden links stay listed.
5. **How a listed link shows it was set by hand.**
   - (a) A new state `ByHand`, number 5 in `adapter-sqlite`, `by-hand` in the JSON of the API. A
     link set by hand is never stale, even with a silent device at one end.
   - (b) A field `by_hand` beside the state, which the reports derive as before. A link set by hand
     with no report would need a state that none of the four says.
   - **Recommended: (a).** The state says how far a link is to be trusted, and an operator's word
     is a level of its own. A silent device still shows as silent on its other links.
6. **The role, and what the API refuses.**
   - (a) This ADR adds to clause 7 of API-rest-on-axum-with-tokens that operate may set a link by
     hand, as its *Out of scope* foresees. The adapter refuses with 422 a scope not defined and
     two ends that are the same device and port. It does not check that a device or placeholder
     exists, as it does not for a merge.
   - (b) As (a), and the adapter also refuses an end that the scope holds no device or placeholder
     for now. The inquiry port lists no placeholders, so it would grow a method.
   - (c) A superseding ADR that restates API-rest-on-axum-with-tokens with the role added. A copy
     of fourteen clauses for one line.
   - **Recommended: (a).** It keeps the endpoint as thin as the one of a merge, and question 1
     gives a link to an unknown end a defined result.

Answers (2026-12-23): 1a, 2a, 3a, 4a, 5a, 6a.

## Decision

We will keep a link set by hand, written as one `topology.correction/1` observation, over the
links the reports derive at its ports.

1. The kind `topology.correction/1` must stand under `schema/scout/topology/correction/v1/`.
   - Its payload must carry an `Action`, whose one value besides unspecified is `ACTION_SET`.
   - It must carry two ends. Each end names a device or a placeholder by its identifier, and a
     port by an interface index, 0 for none, and a name.
   - A correction with the action unspecified must count for nothing.
2. The subject of a correction must hold both ends, each as its device and its port.
   - The end whose items sort first must be the first end.
   - The same two ends, in either order, thus share their subject.
3. `mod-topology` must read the corrections of a scope from its observations.
   - Of the corrections of one subject, the latest by time, then by identifier, must count.
   - Of two that count and share a port, the later must count, and the earlier must not.
   - Along a chain of such pairs, the earlier must not count: a correction a later one overruled
     at a port still overrules the earlier ones at its own ports.
   - A correction whose two ends resolve to one port must count for nothing, and overrule nothing.
4. `mod-topology` must list a link for each correction that counts.
   - Its state must be `ByHand`, which no silent device changes.
   - Its evidence must hold the correction, and the reports of a derived link with the same two
     ends.
   - A device end must end at the device that holds the named identifier as its own or as an
     alias. A placeholder end must end at the device that holds the identifier the placeholder's
     identifier names. An end that no device holds must stay as named.
   - A port must resolve to an interface of its device by its index, else by its name.
5. A derived link at a port of a link set by hand must not be listed.
   - The reports it rests on must stay stored.
   - The ports and placeholders the reports derive must stay listed.
6. The stores must keep the state `ByHand` as they keep the other states.
   - `adapter-sqlite` must store it as a number of its own, without a new schema version.
7. The REST adapter must write a link set by hand as one `topology.correction/1` observation.
   - A token of the role operate or administer may set a link. A token of the role read must get
     403. This adds to clause 7 of
     [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md).
   - The adapter must refuse with 422 a scope not defined, and two ends of the same device and
     port.

**Out of scope:**

- removing a link by hand, set or derived, which the backlog holds;
- which token wrote a correction, which the backlog holds as well;
- a check that the device or placeholder an end names exists.

## Latitude

- The path of the endpoint and the JSON shape of an end. No ADR; the tests of the adapter pin
  them.
- The names of the identifier kinds in the subject. No ADR; the comment of the schema states
  them.
- Where the rule stands in `mod-topology`, as long as it runs after the fold and the conflicts of
  the reports. No ADR.

## Alternatives considered

- **The store keeps links set by hand beside the derived ones** — the store would decide what a
  link is, against [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md). The maintainer chose
  the observation in question 6a of API-rest-on-axum-with-tokens.
- **An end named by identifiers such as an address** (question 1 b) — an address moves between
  devices, and the link would move with it.
- **The `Port` of `topology.neighbor/1`** (question 2 b) — fields only a report needs, and two
  kinds tied together.
- **No action in the payload** (question 3 b) — a removal would need a field whose absence means
  set.
- **A derived link at the same port listed in conflict** (question 4 b) — the operator's word
  would not win, only contest.
- **Only the same two ends joined** (question 4 c) — fails the third criterion of the ticket.
- **A field beside the state** (question 5 b) — a link with no report has no state of the four.
- **An existence check of each end** (question 6 b) — a new method of the inquiry port for a
  check a merge does not make.
- **A superseding ADR for the role** (question 6 c) — a copy of fourteen clauses for one line.
- **No decision** — G-13 stays open for links, and the backlog item on removal has nothing to
  remove.

## Sources / Prior art

- The feature spec of snmp-discovery, its section *Links*, and its tickets 06 and 18.
- [API-rest-on-axum-with-tokens](API-rest-on-axum-with-tokens.md), its questions 6 and 7 and its
  *Out of scope*;
  [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md);
  [ARC-protobuf-schemas](ARC-protobuf-schemas.md).
- The code as of this proposal: `inventory.correction/1` and its reading in
  `crates/mod-inventory/src/sighting.rs`; `crates/adapter-rest/src/correction.rs`; the rules in
  `crates/mod-topology/src/lib.rs` and `port.rs`; the state numbers and `prune` in
  `crates/adapter-sqlite/`.
- RFC 2863, the interface table, for an interface index of 1 or more.
- The backlog items on removing a link by hand and on the token of a correction.
- No other external source was consulted. The decision follows the project's own pattern and adds
  no dependency.

## Consequences

- Positive: G-13 holds for links. A link set by hand outlasts every derivation and the retention.
- Positive: the link names its correction, and the reports that agree with it, which serves Q-3.
- Positive: the rule is a pure function of the topology's input, tested from generated
  observations against both adapters, which serves Q-6.
- Negative / trade-offs: at a shared port, a link set by hand hides the other derived links there.
- Negative / trade-offs: a link set by hand to a device that left shows no staleness.
- Negative / trade-offs: a mistyped device end yields a link to a device identifier that no
  device holds until a removal exists.
- Negative / trade-offs: a binary from before this decision opens the database and fails where it
  reads a link set by hand, since state 5 comes without a schema version. No release exists, so
  no such binary is in the field.
- Follow-ups: removing a link by hand; the token that wrote a correction.

## Enforcement

- Tests of `mod-topology`, from generated observations and devices, cite this ADR with
  `Verifies: ARC-hand-set-links-are-corrections`:
  - a correction gives a link in the state `ByHand` with the correction as evidence (clause 4);
  - a derived link with the same two ends joins its reports to that evidence (clause 4);
  - a derived link at either port to another end is not listed, and its placeholder is (clause 5);
  - of two corrections of the same ends, the later counts (clause 3);
  - of two corrections that share a port, the later counts (clause 3);
  - a placeholder end goes to the device that later holds its identifier (clause 4);
  - a device end goes to the device that holds it as an alias (clause 4);
  - a silent device leaves a link set by hand in its state (clause 4).
- The tests in `crates/app/tests/topology.rs`, against both adapters, cite this ADR. A link set by
  hand stays listed and set by hand after a later batch derives the scope anew (clauses 3, 6).
- The HTTP tests in `crates/app/tests/rest.rs` cite this ADR. An operate token sets a link, which
  is then listed as set by hand with its correction as evidence. A read token gets 403. A scope
  not defined and two equal ends get 422 (clause 7).
- A test of `adapter-rest` cites this ADR. The same two ends in either order give the same subject
  (clause 2).
