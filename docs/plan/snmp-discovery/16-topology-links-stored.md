# Ticket: The links of the topology are derived in each batch and stored

## What to build

Ticket 04 landed `mod-topology` as a free function,
`mod_topology::links(&TopologyInput { observations, devices })`, like `mod-discovery`. Nothing
calls it, and no link is stored. Tickets 06 ("given stored devices and links") and 10 ("derives
inventory and topology", "its links are stale") rest on links that the core derives with each
batch and the repository keeps. The maintainer decided on 2026-12-22 that this is a ticket of its
own.

The core derives the topology of a scope after its inventory, from the stored observations and
the devices the inventory derived, and stores the result with the devices, in the unit of work of
the batch. It needs:

- the devices of the inventory in the derive input of the topology, which `DeriveInput`
  (`crates/core-app/src/derive.rs`) does not carry. Its earlier results
  (`DeriveInput::earlier`, ARC-derivers-read-their-earlier-results §1) are the module's own
  and hold no device of the inventory. How the devices reach the topology, by the order of the
  derivers or by a wider derive input, is decided in the ADR this ticket stops at;
- links, placeholders, ports, and loop hints in `Derived`, which holds devices only;
- the types of the topology (`Link`, `End`, `EndDevice`, `PortRef`, `PortHint`, `State`,
  `Placeholder`, `Port`, `Loop`) moved from `mod-topology` to `core-model`, so that the core and
  the API name them;
- the repository port storing and listing them, and both adapters, `adapter-memory` and
  `adapter-sqlite`, with the shared repository tests;
- `crates/app/` handing the topology to the core with the inventory.

The topology rests on three facts of the repository. This ticket keeps the first true. Ticket 17
(`docs/plan/snmp-discovery/17-failures-as-complete-lists.md`) takes the other two, by the
maintainer's answer of 2026-12-23:

- **The list of neighbours must not mix LLDP and CDP.** Ticket 14 makes the repository compare a
  complete list whole with the last complete list of its scope, subject, kind, and run.
  `mod-topology` keys a list of neighbours by protocol as well, so that a complete LLDP list
  replaces no CDP report. Both protocols send `topology.neighbor/1`, so a list of the
  repository's key holds both. The repository must not drop, nor replace, the reports of one
  protocol because of the list of the other.
- **A repeated failure must count.** An observation equal to the last stored one of its key is
  dropped. A device that fails, answers, and fails again with the same step and reason then has
  its second `collect.failure` dropped, so it does not count as silent and its links are not
  stale.
- **An unchanged answer after a failure must count.** A device that answers, fails, and answers
  again with the same facts has every observation of its last run dropped. Its latest stored run
  is then the failed one, and its links stay stale though it answers.

A device whose last neighbour of one protocol is gone must lose that link. Its neighbour table is
read to its end with no rows; ticket 14 gives that a form as a complete, empty list, and ticket
09 sends it. `mod-topology` reads it as a complete list of that device and protocol that names no
neighbour, so it replaces the earlier list of that protocol and leaves the other protocol's.

The form in which the links are stored, the types of the topology in `core-model`, the derive
input that carries the devices, the repository port, and the SQLite schema, is decided by an ADR
before the code, as ticket 15 did and ticket 06 does.

## Acceptance criteria

- [ ] Given two devices that report each other in a batch, when the batch is stored, then the
      repository lists one confirmed link between them, with both reports as its evidence.
- [ ] Given a one-sided link stored, when a later batch holds a complete neighbour list of its
      reporting device that names another neighbour and not this one, then the link is no longer
      listed; given an incomplete list instead, then it is still listed. Given a confirmed link
      and such a list of one end, then the link is listed as one-sided.
- [ ] Given a device whose complete LLDP list and complete CDP list each name a neighbour in one
      run, when the next run's complete LLDP list names another neighbour and its CDP list is
      unchanged, then the link reported by CDP is still listed.
- [ ] Given a device that reports `[N1, N2]` in one run and `[N2, N3]` in the next, both
      complete, then the links to N2 and N3 are listed and the link to N1 is not.
- [ ] Given a device with a stored link from its LLDP list and one from its CDP list, when a later
      run reads its LLDP neighbour table to its end with no rows, then the complete, empty list
      is recorded, the link from LLDP is no longer listed, and the link from CDP is still listed.
- [ ] Given a neighbour no device matches, then the link ends at a placeholder; when a later batch
      makes it a device, then the stored link ends at that device and the placeholder is gone.
- [ ] Given the same batches stored in `adapter-memory` and in `adapter-sqlite`, then both list the
      same links, placeholders, ports, and loop hints, by the shared repository tests.
- [ ] Given a stored link, when the batch is derived again with no new observation, then the
      stored link is unchanged.

## Read first

- Touches: `crates/core-app/`, `crates/core-model/`, `crates/mod-topology/`,
  `crates/adapter-memory/`, `crates/adapter-sqlite/`, `crates/app/`
- Glossary: Link, Placeholder, Evidence, Stale, Complete list, Port hint, Loop hint, Shared port.
- ARC-ports-and-adapters §9 (a domain module derives from its input alone);
  ARC-derivers-read-their-earlier-results (the earlier results in the derive input); the SQLite
  ADR of ticket 02 (the unit of work of a batch and its derivation).
- The golden path and the entry of `mod-topology` in `docs/ARCHITECTURE.md`; the spec's section
  *Links*.
- Seam: the core fed with batches of generated observations, through the repository contract,
  against both adapters.

## Blocked by

- docs/plan/snmp-discovery/14-complete-component-lists.md

## Mode

unattended —
- a test decides each criterion;
- the scope is the derive input and output of the core, one domain module's types, and the
  repository's results; a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong link shows in the criteria's tests, run against both adapters;
- stop: the ADR on the form of the stored links (the types of the topology in `core-model`, the
  derive input that carries the devices, the repository port, the SQLite schema) is written and
  waits for the maintainer before the code; past three failing attempts at one criterion; or where
  keeping LLDP and CDP apart needs the repository to read a payload, or a change of the
  observation's key or of the `topology.neighbor/1` schema, beyond an added field. The session then
  writes its state and the open case here and hands off.

## State

2026-12-23: stopped at the ADR, as the *Mode* says. No production code is written.

- Proposed: `docs/adr/ARC-topology-derives-after-the-inventory.md`, which waits for the
  maintainer. Its *Decision* follows the recommendations below. The answers revise it before the
  code.
- The paths of *Read first* match the tree.

Questions for the maintainer, one batch. Each names the alternatives and the recommendation; the
ADR's *Context* gives the reasons.

1. **The types of the topology in `core-model`:** (a) moved as they stand into
   `core_model::topology`, carried in one field `Derived::topology`; (b) the same, as four flat
   fields of `Derived`; (c) types of `core-model`'s own that `mod-topology` converts to.
   Recommended: (a).
2. **How the devices reach the topology:** (a) `DeriveInput::devices`, the devices of the
   derivers before it in the same unit of work, the inventory wired first, `mod-topology` a
   `Deriver`; (b) a second trait the core calls after every deriver; (c) the inventory's committed
   devices through `Stored::derived`, one batch late; (d) the topology derives devices itself.
   Recommended: (a).
3. **The repository port:** (a) no new method, all read through `Stored::derived`; (b) a paged
   `links` filtered by scope and by a device or placeholder at either end, the rest through
   `Stored::derived`; (c) four paged methods now. Recommended: (b).
4. **The SQLite schema:** (a) version 4 with a table per type, rows by module, derive scope, and
   position, an encoded body, and the scope and both ends of a link as indexed columns; (b) one
   encoded row per derive scope; (c) every field a column. Recommended: (a).
5. **Whether the repository's list key carries the protocol:** (a) no; a source sends the
   neighbour tables of one subject and run in one batch, as ticket 09 does, and `mod-topology`
   keeps the protocols apart; (b) an added envelope field that names the part of a list, in the
   key; (c) a kind per protocol; (d) the repository decodes the protocol. Recommended: (a). It
   accepts two costs: both tables stored again in every run where one is cut off, and a pruning
   gap where one table is cut off in every run for the whole retention.
6. **A repeated failure and an unchanged answer after a failure** (criteria 6 and 7), outside the
   form of stored links. Today the repository drops both, and a failure before the engine ID is
   known has another subject than the answer. (a) Each query sends its failures as a complete
   `collect.failure/1` list under the asked address alone, an empty one when nothing failed, with
   an added field whether the target answered; (b) the repository stores an unchanged state again
   after a failure of its subject; (c) the repository keeps the last run per key, and the core
   derives every batch. Recommended: (a), as an ADR and a ticket of their own, which take criteria
   6 and 7 from this ticket. Ticket 16 then changes neither the collector nor a schema.

2026-12-23, the maintainer's answers:

- 1a, 2a, 3b, 4a, and 5a, as recommended: no protocol in the list key; one batch per device
  carries LLDP and CDP.
- The text of `docs/adr/ARC-topology-derives-after-the-inventory.md` is accepted as it stands.
  Its status stays proposed on this branch; the dispatcher flips it with the hand-off.
- 6a: each query sends its failures as a complete `collect.failure/1` list with a field whether
  the target answered, under an ADR and a ticket of their own. Criteria 6 and 7 moved to
  `docs/plan/snmp-discovery/17-failures-as-complete-lists.md`, which ticket 10 now waits for too.

Next session: turn the criteria into failing tests through the shared repository tests, against
both adapters, and implement the ADR.
