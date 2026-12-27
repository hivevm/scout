# Ticket: Two switches without neighbour reports are a derived link where their tables leave no
doubt

<!-- Cut from docs/plan/endpoints-from-mac-and-arp-tables/spec.md on 2026-12-27. The maintainer
     decided question 2 of step 2.1 on 2026-12-27 by its recommendation a, the strict complement
     criterion, and named its limits (point 13). Every value here is a documentation value. -->

## What to build

The topology derives a link between two switches whose facing ports have no neighbour report,
where each learned the other there and the switches each learned there are disjoint and together
every other switch of the scope.

- `mod-topology` gathers, per port of each forwarding device, the forwarding devices it learned
  there, by the lookup of ticket 02 (clauses 2 to 4 of ARC-links-derived-from-forwarding-tables).
- The rule of clause 7, and no link of clause 7 at a port that would link to more than one port
  (clause 8). The evidence is the entries of both ports that name the other switch (clause 9).
  Clauses 10 and 11 and the stale state hold as in ticket 03.
- The entry of `mod-topology` in `docs/ARCHITECTURE.md` states the rule and its known limits: two
  managed switches with an unmanaged one between them look adjacent; a scope that spans a router
  finds no switch link; a port to another switch with no neighbour report and no MAC address of
  a forwarding device is an access port, so an endpoint behind it is linked there, shared, and an
  endpoint of a queried switch also learned there gets no link, no location, and no move; an
  endpoint that moved away from a silent switch has no link
  (ARC-links-derived-from-forwarding-tables, *Consequences*).

## Acceptance criteria

- [ ] Given a chain of switches A, B, C, D, no neighbour reports, A's port 1 learning B, C, D,
      B's port 2 learning A and port 1 learning C and D, C's port 2 learning A and B and port 1
      learning D, and D's port 2 learning A, B, C, when the topology derives, then it lists the
      derived links A1–B2, B1–C2, and C1–D2 and no other, each with its entries as evidence:
      `two_switches_whose_facing_ports_learn_complementary_switches_are_a_derived_link` of
      `crates/mod-topology/tests/forwarding.rs`.
- [ ] Given the same chain where B's port 1 lacks D, then no link of B and C, and the links A1–B2
      and C1–D2 stay: `a_switch_missing_from_both_facing_ports_gives_no_switch_link`.
- [ ] Given a port that the rule would link to two ports, then neither link:
      `a_port_that_would_link_two_ports_gives_no_switch_link`.
- [ ] Given an LLDP report of B at port 2, then no derived link at B port 2, and the LLDP link
      stands: the test of criterion 1 has a second case,
      `a_facing_port_with_a_neighbour_report_gives_no_switch_link`.
- [ ] Given the endpoints of ticket 03's tests, they pass unchanged.
- [ ] Given each new test, the line above it cites
      `Verifies: ARC-links-derived-from-forwarding-tables G-9 Q-3`.
- [ ] Given the change, `git diff <base>...HEAD -- crates/*/tests/ | grep -c '^-[^-]'` counts
      0, `git diff --stat <base>...HEAD -- docs/adr/ docs/SPECIFICATION.md schema/` shows
      nothing, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from: the head of the branch it starts from,
not `origin/main`. That branch is the spec's `feat/` branch, cut from `main` once this plan is on
`main`.

## Read first

- Touches: `crates/mod-topology/src/`, `crates/mod-topology/tests/forwarding.rs`,
  `docs/ARCHITECTURE.md`.
- `docs/adr/ARC-links-derived-from-forwarding-tables.md` clauses 2 to 11 and its *Sources*.
- Glossary: link, uplink, shared port.
- The golden path: ticket 03's rule of an endpoint link and its tests.
- The seam: the topology's `Deriver`.

## Blocked by

- docs/plan/endpoints-from-mac-and-arp-tables/03-an-endpoint-at-an-access-port-is-a-derived-link.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, each answered:

- Tests decide criteria 1 to 6, a search and `nuc gate` the last.
- The scope is one rule of the topology. A wrong result costs one revert.
- It changes no ADR and not the specification, and touches no credential code
  (clauses 1, 11 of DEV-agent-harness-of-three). One open ticket, worked in sequence.
- A wrong result shows as a link the chain does not hold, or a test of ticket 03 failing.
  Criteria 1 and 2, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off where the maintainer sent
  ARC-links-derived-from-forwarding-tables back or superseded it, or its text changed since the plan
  landed on `main` other than by its flip to accepted, where the rule of clause 7 gives a link the
  chain of criterion 1 does not hold, or where `nuc gate` is still red after three attempts at one
  cause.
