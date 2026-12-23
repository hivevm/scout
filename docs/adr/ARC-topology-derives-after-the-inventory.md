# ARC-topology-derives-after-the-inventory: The topology is a deriver that reads the devices the inventory derived in the same unit of work, and its links are stored as results of their own rows

- **Status:** 🟡 proposed
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** the derive input, `Derived`, and the Repository port of `crates/core-app/` and its contract tests, `crates/core-model/`, `crates/mod-topology/`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, the wiring of the derivers in `crates/app/`

## Context

Ticket 04 of snmp-discovery landed `mod-topology` as a free function,
`mod_topology::links(&TopologyInput { observations, devices })`. Nothing calls it, and no link is
stored. The REST API (ticket 06) lists stored links, and a run (ticket 10) derives inventory and
topology and marks links stale. Ticket 16 wires the topology into the unit of work of a batch.
Its *Mode* stops at this ADR before the code.

The forces:

- **G-8**: one link per pair of ends, confirmed or one-sided, with every report as evidence.
  **G-17**: nothing is removed on an incomplete list or a silent device; links turn stale.
- **Q-3** (trustworthy results): a link names its evidence. A link that rests on a list of one
  protocol must not vanish because of the list of the other protocol.
- **Q-4**: no protocol name stands in the core
  ([ARC-ports-and-adapters §10](ARC-ports-and-adapters.md)). A protocol is a value of a payload,
  never an identifier.
- **Q-5** (scalability): a scope of 50,000 devices holds about as many links. A filter of the API
  by device must not decode the whole topology of a scope.
- **Q-6** (offline testability): the topology stays testable from generated observations and
  devices, and both adapters run the shared repository tests.
- [ARC-ports-and-adapters §5, §6, §9](ARC-ports-and-adapters.md): `core-app` depends on no `mod-*`
  crate, a `mod-*` crate depends on no other, and a domain module derives from its input alone.
  So the core cannot name the types of `mod-topology`, and the topology cannot call the inventory.
- [API-sqlite-transaction-per-batch §4](API-sqlite-transaction-per-batch.md): a batch and the
  results derived from it commit in one unit of work.
- [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md): a
  deriver gets its own earlier results of the scope. The inventory's devices of the same batch are
  no earlier result of the topology, and the inventory's committed devices are one batch late.
- The repository keys a stored state by scope, subject, and kind. Ticket 14 compares a complete
  list whole with the last complete list of its key, by the run. `topology.neighbor/1` carries the
  protocol in its payload alone, so the LLDP and CDP reports of one subject and run are one list
  to the repository. Ticket 09 sends both tables of one subject in one batch, and an empty table as
  a complete, empty list whose payload sets the protocol alone.

This decision binds the core's derive contract, the repository port, and the schema of
`adapter-sqlite`. A schema version is costly to reverse, and a reader would take a deriver that
reads another module's devices for a breach of
[ARC-ports-and-adapters §9](ARC-ports-and-adapters.md).

### Questions for the maintainer

The maintainer was not in the session that wrote this proposal. Each question names the
alternatives and the recommendation. The *Decision* below follows the recommendations, and the
answers revise it.

1. **The types of the topology in `core-model`.**
   - (a) Move `Topology`, `Link`, `End`, `EndDevice`, `PortRef`, `PortHint`, `State`,
     `Placeholder`, `Port`, and `Loop` as they stand into a module `core_model::topology`.
     `mod-topology` keeps its rules and `PortKey`. `Derived` gains one field `topology:
     Topology`, empty for the inventory.
   - (b) As (a), with four flat fields `links`, `placeholders`, `ports`, and `loops` in `Derived`.
   - (c) `core-model` gets types of its own, and `mod-topology` converts to them. Two copies of one
     shape, for no present need.
   - **Recommended: (a).** One field keeps a deriver's results apart. A test that the inventory
     yields an empty topology and the topology yields no devices is one comparison.
2. **How the devices reach the topology.**
   - (a) `DeriveInput` gains `devices`: the devices every deriver before this one derived for the
     same scope in the same unit of work. `app` wires the inventory first and the topology second.
     `mod-topology` implements `Deriver` and keeps no free entry point.
   - (b) A second trait in `core-app`, called by the core after every deriver, with the devices of
     all of them. The order lives in the type, but the core gets a second kind of domain module,
     with its own wiring and its own results.
   - (c) The topology reads the inventory's committed devices through `Stored::derived`. They are
     those of the batch before, so a new device ends its links at a placeholder for one batch.
   - (d) The topology derives the devices itself. It would duplicate the inventory's rules, which
     [ARC-ports-and-adapters §6](ARC-ports-and-adapters.md) forbids.
   - **Recommended: (a).** It is one field and one loop variable in the core. The input stays the
     module's alone, since the core hands the devices in, and
     [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md) holds.
3. **The repository port.**
   - (a) No new method. The topology is read through `Stored::derived` of the derive scope
     `topology`, and ticket 06 adds the lists the API needs.
   - (b) `links(&LinkFilter, Page) -> Paged<Link>`, filtered by scope and by a device at either
     end, ordered by scope and position. Placeholders, ports, and loop hints are read through
     `Stored::derived` until the API needs a list of them.
   - (c) Four paged methods now, one per type.
   - **Recommended: (b).** Links are what tickets 06 and 10 list, and the filter by device is the
     one Q-5 makes a column of. The other three wait for a need, as the principle of simplicity
     asks.
4. **The SQLite schema.**
   - (a) Schema version 4 adds a table per type, each row keyed by module, derive scope, and
     position, the rest encoded as one Protobuf body, as `devices` is. `topology_links` also holds
     the scope and the device or placeholder of each end as columns, with an index per end.
   - (b) One row per derive scope holding the whole `Topology` encoded. It is the least schema,
     but a filter by device decodes the scope's whole topology, against Q-5.
   - (c) Every field a column. It costs a schema step for each field the topology gains.
   - **Recommended: (a).** It is the pattern of `devices`. Its migration creates tables and carries
     no row over, since no topology was stored before.
5. **Whether the repository's list key carries the protocol.**
   - (a) The key stays scope, subject, and kind. A source must send the neighbour tables of one
     subject and run in one batch, as ticket 09 does. `mod-topology` keeps the lists of each
     protocol apart, by the payload. Equal sorted payloads mean equal lists of each protocol, so
     the repository drops no change of one protocol.
   - (b) The envelope gains an added field that names the part of a list, such as the protocol, and
     the repository keys by it too. The repository still reads no payload. The envelope, both
     adapters' keys, and ticket 09 change, and the field repeats what the payload says.
   - (c) One kind per protocol. A protocol would stand in a kind's name, against Q-4.
   - (d) The repository decodes the protocol of `topology.neighbor/1`. A store that reads a payload
     breaks `core-model`'s rule that only a domain module decodes one, and the ticket's stop.
   - **Recommended: (a).** It costs no change of the envelope. Two costs remain, both outside the
     ticket's criteria:
     - With one table complete and the other cut off, both are stored again in every run. The
       backlog item on incomplete lists stored again holds it.
     - Pruning keeps the last complete list of a key and what follows it. Where the last complete
       list holds one protocol alone, because the other table was cut off in that run, the older
       complete list of the other protocol is pruned once it is past the retention. Only its
       entries that the cut-off table still read survive, as incomplete entries. This needs a table
       cut off in every run for the whole retention. Should the maintainer rate it higher, (b) is
       the remedy, as a superseding ADR.
6. **Outside this ADR: a repeated failure and an unchanged answer after a failure.** The ticket
   keeps both true, but neither is a form of stored links. The repository drops a failure equal to
   the last of its key, and every observation of an unchanged answer. So `mod-topology` sees a
   device's latest run wrong in both cases. The subjects differ as well: a failure before the
   engine ID is known names the address alone, an answer the address and the engine ID.
   - (a) Each query sends its failures as a complete list of `collect.failure/1` under the asked
     address alone. A query without failure sends the complete, empty list. An added field says
     whether the target answered. The list changes at each change between answer and failure, so
     the repository stores each change and drops a steady state. It touches `collector`,
     `adapter-snmp`, the schema, and `mod-topology`'s rule of silence.
   - (b) The repository stores an unchanged state again after a failure of its subject. It names a
     kind in the repository and misses where the subjects differ.
   - (c) The repository keeps per key the last run that sent it, and the core derives on every
     batch. API-sqlite-transaction-per-batch rejected deriving every batch, for Q-5.
   - **Recommended: (a), as an ADR and a ticket of their own.** The two criteria of ticket 16 on
     stale links move there. Ticket 16 then needs no change of the collector or of a schema.

## Decision

We will run the topology after the inventory on its devices of the same batch, and store its
results in rows of their own.

1. The types of the topology must stand in `core-model`, in a module `topology`.
   - `Derived` must carry them in one field `topology`, beside `devices`.
   - `mod-topology` must keep its rules and its private types, and must name the types of
     `core-model`.
2. `DeriveInput` must carry `devices`: the devices every deriver before it derived for the same
   scope in the same unit of work.
   - The core must run the derivers in the order `app` wires them.
   - `app` must wire the inventory before the topology.
   - A deriver must derive only from its input, as
     [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md) says. The devices in its input are
     part of that input.
3. `mod-topology` must implement `Deriver` of `core-app`. It must not depend on another `mod-*`
   crate.
4. The repository port must list links by a filter and a page, as it lists devices.
   - The filter must take a scope and a device or placeholder at either end.
   - Placeholders, ports, and loop hints must be read through `Stored::derived`.
5. `adapter-sqlite` must store each link, placeholder, port, and loop hint as one row of a table
   of its type, keyed by module, derive scope, and position.
   - A link row must hold its scope and each end's device or placeholder as columns, each end
     indexed.
   - The step to the new schema version must create the tables and must carry the results over
     ([ARC-derivers-read-their-earlier-results §6](ARC-derivers-read-their-earlier-results.md)).
6. The repository's key must stay scope, subject, and kind.
   - A source must send the neighbour observations of one subject and run in one batch.
   - The repository must not read a payload to keep the lists of two protocols apart.
   - `mod-topology` must keep the lists of each protocol apart.

**Out of scope:**

- how a repeated failure and an unchanged answer after a failure count, which the Context's sixth
  question leaves to an ADR of its own;
- the inquiry port and the REST lists of links, placeholders, ports, and loop hints, which the
  API ticket decides;
- a link set by hand;
- the pruning gap named in the Context's fifth question.

## Latitude

- The names of the tables, of the columns, and of the encoded bodies. No ADR.
- Whether `adapter-memory` filters links by a scan or by an index. No ADR.
- The order of the links in `Derived`, as long as the same input derives the same order. No ADR.

## Alternatives considered

- **Flat fields in `Derived`** (question 1 b) — four fields where one keeps the topology whole.
- **Types of `core-model`'s own, converted** (question 1 c) — two copies of one shape.
- **A second trait for the topology** (question 2 b) — a second kind of domain module in the core
  for one module.
- **The inventory's committed devices** (question 2 c) — one batch late. A new device would end
  its links at a placeholder until the next batch reaches its scope.
- **The topology derives devices itself** (question 2 d) — duplicates the inventory's rules.
- **No new method of the port** (question 3 a) — the shared tests could compare `derived`, but
  ticket 06 would then design the store's query of links from the API's side.
- **Four paged methods** (question 3 c) — three of them without a present caller.
- **One encoded row per derive scope** (question 4 b) — a filter by device decodes a scope's
  whole topology.
- **Every field a column** (question 4 c) — a schema step per new field.
- **An envelope field that names the part of a list** (question 5 b) — repeats the payload's
  protocol in the envelope, and changes the key of every adapter, for a pruning gap that needs a
  table cut off for the whole retention.
- **One kind per protocol** (question 5 c) — a protocol name in a kind, against Q-4.
- **The repository decodes the protocol** (question 5 d) — a store that reads a payload.
- **No decision** — `mod-topology` stays unwired. Tickets 06 and 10 have no stored link to list.

## Sources / Prior art

- The feature spec of snmp-discovery, its sections *Links* and *Storage*, and its tickets 06, 09,
  10, 14, and 16.
- [ARC-ports-and-adapters](ARC-ports-and-adapters.md),
  [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md), and
  [API-sqlite-transaction-per-batch](API-sqlite-transaction-per-batch.md).
- The code as of this proposal: `DeriveInput` and `Derived` in `crates/core-app/src/derive.rs`,
  `Core::derive` in `crates/core-app/src/core.rs`, the port in `crates/core-app/src/ports.rs`, the
  types and `silent` in `crates/mod-topology/src/lib.rs`, and `store`, `prune`, and the schema
  steps in `crates/adapter-sqlite/src/lib.rs`.
- The backlog items on incomplete lists stored again in every run and on a subject no longer
  asked.
- No external source was consulted. The decision arranges the project's own crates and adds no
  dependency.

## Consequences

- Positive: links are derived and stored in the batch that changed their reports, with the
  devices of the same batch. That serves G-8 and Q-3.
- Positive: the topology stays a pure function of its input, testable from generated observations
  and devices, which serves Q-6.
- Positive: a filter of links by device reads an index, not a scope's whole topology, which serves
  Q-5.
- Negative / trade-offs: the derivers have an order. A wiring that puts the topology first
  derives every link to a placeholder. A test of `app` holds the order.
- Negative / trade-offs: `Derived` grows a field each module but one leaves empty.
- Negative / trade-offs: the list key without the protocol keeps the two costs of the fifth
  question: lists stored again where one table is cut off, and the pruning gap.
- Follow-ups: how a repeated failure and an unchanged answer after a failure count.
- Follow-ups: the REST lists of links, placeholders, ports, and loop hints.

## Enforcement

- The tests in `crates/app/tests/topology.rs`, which run the core wired by `app` against both
  adapters, cite this ADR with `Verifies: ARC-topology-derives-after-the-inventory`:
  - two devices that report each other in one batch give one confirmed link. The port lists it
    with both reports as evidence (clauses 2, 4, 5);
  - a complete LLDP list that names another neighbour leaves the link that CDP reports listed,
    with no payload read by the repository (clause 6);
  - a placeholder that a later batch makes a device leaves the link ending at that device
    (clause 2);
  - the same batches give the same links, placeholders, ports, and loop hints in both adapters
    (clauses 4, 5).
- A test of `adapter-sqlite` cites this ADR. A database of schema version 3 opens, migrates,
  and keeps its devices (clause 5).
- A test of `app` cites this ADR. The wired core lists a confirmed link between two devices that
  report each other. The test fails when the topology is wired before the inventory (clause 2).
- The architecture test keeps `mod-topology` free of other `mod-*` crates (clause 3).
