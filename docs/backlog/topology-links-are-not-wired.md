# The links of `mod-topology` are derived but neither wired nor stored

**Observed:** Ticket 04 landed `mod-topology` as a free function,
`mod_topology::links(&TopologyInput { observations, devices })`, like `mod-discovery`. Its
*Touches* named `crates/app/`, but nothing calls it: the `Deriver` of `core-app` cannot carry it.
Tickets 06 ("given stored devices and links") and 10 ("derives inventory and topology", "its links
are stale") rest on links that are derived in a run and stored, and neither names the work. It
is:

- the devices of the inventory in the derive input of the topology, which `DeriveInput`
  (`crates/core-app/src/derive.rs`) does not carry: by the order of the derivers, or by the
  earlier results ticket 15 hands each deriver;
- links in `Derived`, which holds devices only;
- the link types (`Link`, `End`, `EndDevice`, `PortRef`, `State`, `Placeholder`, `Port`, `Loop`)
  moved from `mod-topology` to `core-model`, so that the core and the API name them;
- the repository port storing and listing links, and both adapters, `adapter-memory` and
  `adapter-sqlite`, with the shared repository tests.

The wiring rests on two facts of the repository, in both adapters (`adapter-memory` and
`adapter-sqlite`, `src/lib.rs`, where each stores a batch). An observation whose payload and
completeness equal the last stored one of its scope, subject, and kind is dropped.

- **Lists.** Each neighbour is one observation of one key. A device that reports `[N1, N2]` in
  r1 and `[N2, N3]` in r2 has `N3` alone stored for r2, complete. `mod-topology` then replaces
  r1's list with `[N3]`, and the live link to `N2` is gone. Ticket 14 changes the comparison to
  whole lists by run, so the wiring must not land before it. Ticket 14 keys a list by scope,
  subject, kind, and run; `mod-topology` keys a neighbour list by protocol as well, so that a
  complete LLDP list replaces no CDP report. The repository's list must not mix the two.
- **A repeated failure.** A device that fails, answers, and fails again with the same step and
  reason has its second `collect.failure` dropped, since it equals the last stored one of its
  key. The device then does not count as silent, and its links are not stale. Ticket 10's
  fourth criterion meets this.

Whether this becomes a ticket of its own or widens ticket 06, 10, or 15 is the maintainer's
decision.

**Where:** `crates/core-app/src/derive.rs` (`DeriveInput`, `Derived`), the repository port of
`core-app`, `crates/adapter-memory/`, `crates/adapter-sqlite/`, `crates/core-model/`,
`crates/app/`; `docs/plan/snmp-discovery/06-rest-api.md`, `10-run-end-to-end.md`,
`14-complete-component-lists.md`, `15-fixed-device-ids.md`.
