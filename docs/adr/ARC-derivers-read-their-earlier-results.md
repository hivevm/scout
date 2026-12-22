# ARC-derivers-read-their-earlier-results: Each domain module derives from the observations of a scope and its own earlier results there, which the repository keeps as state

- **Status:** 🟡 proposed
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** the derive input and the Deriver of crates/core-app/, the Repository port of crates/core-app/ and its contract tests, crates/adapter-memory/, crates/adapter-sqlite/, crates/mod-*/

## Context

The maintainer decided on 2026-12-22 that a device gets its identifier when it is first seen and
keeps it. The REST API hands identifiers out, so an operator, a script, and a correction by hand
name devices by them. Today `mod-inventory` computes the identifier from the best identifiers a
device holds. It changes when the device gains a stronger identifier, when a stack gains a unit
with a smaller serial number, and when a merge or a split joins or parts identifiers. The undo of
a merge whose side is known by an address alone lasts only while the device stays at that
address.

The forces:

- **Q-3** (trustworthy results): an identifier that changes behind the API breaks every reference
  a security team holds to a device.
- **G-5**: every merge names its evidence and can be undone. An undo by hand needs a name for each
  side that outlives a move to another address.
- [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md): a domain module derives from its input
  alone, without I/O, a clock, or randomness. It cannot remember what it handed out, so its input
  must carry it.
- [API-sqlite-transaction-per-batch §4](API-sqlite-transaction-per-batch.md): inside the unit of
  work of a batch, the core reads the observations of each changed scope, and the repository
  replaces the results of each derive scope. Results are thus output only. Nothing reads them back
  into a derivation, and they could be dropped and derived anew from the observations.
- Pruning by [API-sqlite-transaction-per-batch §7](API-sqlite-transaction-per-batch.md) deletes
  old changes and keeps only the latest state of each subject and kind. The observations a device
  was founded on may be gone, so the observations alone cannot say which identifier came first.
- **Q-5** (scalability): each batch already reads every stored observation of each changed scope.
  Reading the earlier results of the scope adds a read of the same order.

This ADR is due because it turns derived results from replaceable output into state that a later
derivation depends on. That is a persistence strategy, and it constrains every adapter of the
repository and every domain module. A reader who sees a deriver read its own output would
otherwise take it for a mistake.

The maintainer was not asked the questions of the interrogation in this session. They stand under
*Follow-ups* and in the hand-off.

## Decision

We will hand each domain module its own earlier results of a scope with the observations of that
scope, and keep those results as state.

1. The derive input of `core-app` must carry, beside the scope and its observations, the results
   the same module last committed for the same derive scope.
   - The results are empty for a derive scope without committed results.
2. The core must read the earlier results inside the unit of work of the batch.
   - The core must read them through the view of the store that the repository hands the
     derivation.
3. The repository must return the earlier results of a derive scope as it last committed them.
   - A unit of work that failed must leave the earlier results as they were before it.
   - Every adapter of the repository must give this guarantee. The contract tests of `core-app`
     must hold it.
4. A domain module may derive from its earlier results as well as from the observations. It still
   must not use I/O, a clock, or randomness.
5. A domain module must derive the same results from the same observations and the same earlier
   results.
6. An adapter must not delete or rebuild the results of a derive scope other than by replacing
   them in a unit of work.
   - Pruning must not delete results.
   - A change of an adapter's schema must carry the results over.

**Out of scope:**

- the rules by which `mod-inventory` keeps an identifier, records an alias, and gives a new one,
  which the feature spec and its ticket decide;
- the query of a device by an alias, a field of the device filter of the port;
- the exact signature of the derive input and of the read of earlier results;
- a re-derivation of all scopes after a change of a module's rules.

## Latitude

- Whether the earlier results are the whole `Derived` value or a part a module names. No ADR.
- Whether an adapter stores the earlier results in the table it lists devices from or in a table
  of its own. No ADR, as long as clause 3 holds.
- How a domain module derives a new identifier from the first observation that founded a device.
  No ADR, as long as clause 5 holds.

## Alternatives considered

- **An identifier from the first observation of a device, from the observations alone** — keeps
  results a pure function of the observations. Pruning deletes the founding observation, and then
  the identifier changes, against the maintainer's decision.
- **An identity registry as a port of its own** — the repository keeps a map from identifiers to
  device identifiers, and the core hands it to the deriver. It carries the same state as the
  earlier results, but as a second kind of result with its own port, contract, and tables. Each
  further module that must keep a name, such as a link of the topology, would need another.
- **Identifiers as observations the core stores** — the deriver emits an assignment that the core
  appends to the batch as an observation of its own kind. Results then stay derived from
  observations, and pruning keeps the latest assignment. But a domain module would write
  observations, which are what sources saw, not what the core concluded. The core would also need
  a second append inside the unit of work, and the assignment would be its own source of truth
  anyway.
- **A random or clock-based identifier given by the core or an adapter** — a domain module may use
  neither ([ARC-ports-and-adapters §9](ARC-ports-and-adapters.md)). The adapter would have to
  learn which derived device is new, which is domain logic. Two derivations of the same
  observations would also differ.
- **Identifiers that change, with a redirect from the old one** — the API would answer under a
  former identifier. The store would have to keep every former identifier anyway, and the
  maintainer decided against changing identifiers.
- **No decision** — the identifier keeps changing as described in the Context. Ticket 06 hands out
  identifiers that break.

## Sources / Prior art

- The feature spec of snmp-discovery, its section *Device identity*, and its ticket on fixed
  device identifiers.
- [ARC-ports-and-adapters §9](ARC-ports-and-adapters.md),
  [API-sqlite-transaction-per-batch §4](API-sqlite-transaction-per-batch.md), and
  [API-sqlite-transaction-per-batch §7](API-sqlite-transaction-per-batch.md).
- The code as of this proposal: `DeviceId` in `crates/core-model/src/device.rs`, which documents
  why the identifier is not stable, and `anchor` in `crates/mod-inventory/src/output.rs`.
- No external source was consulted. How comparable inventories, such as NetBox Discovery or BMC
  Discovery, keep the identity of a node was not verified for this proposal.

## Consequences

- Positive: an identifier handed out stays, which serves Q-3. A correction by hand can name a
  device by it, so an undo outlasts a move to another address, which serves G-5.
- Positive: the derivation stays free of I/O, a clock, and randomness, and stays testable from
  generated observations and generated earlier results, which serves Q-6.
- Negative / trade-offs: the results are no longer a function of the observations alone. A lost
  results table loses the identifiers, and so does a store that is rebuilt from observations. A
  backup must hold the results.
- Negative / trade-offs: a fix of a module's rules applies to what it derives next, on top of the
  earlier results. It does not rename what was handed out.
- Negative / trade-offs: each batch reads the earlier results of each changed scope inside the
  transaction, which the load test measures against Q-5.
- Negative / trade-offs: the derive input, the view of the store, both adapters, and the contract
  tests change together.
- Follow-ups: the questions of the interrogation that this session could not ask the maintainer:
  whether a fresh derivation of all scopes after a change of rules is ever wanted, and whether the
  earlier results should be a part a module names rather than the whole result.
- Follow-ups: the query of a device by an alias in the REST API.

## Enforcement

- The contract tests of `core-app`, which both adapters run, cite this ADR with
  `Verifies: ARC-derivers-read-their-earlier-results`:
  - a derivation reads the results the same module last committed for the same derive scope
    (clauses 1 to 3);
  - a failed unit of work leaves the earlier results as they were (clause 3);
  - pruning leaves the results (clause 6).
- The tests of `mod-inventory` that derive from generated observations and earlier results cite
  this ADR:
  - a device keeps its identifier after its founding observations are gone (clause 4);
  - the same observations derived twice from empty earlier results give the same identifiers
    (clause 5).

**Not mechanically decidable:** clause 6 beyond pruning, because a schema migration that drops the
results is code not yet written. Review holds it.
