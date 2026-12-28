# ARC-links-derived-from-forwarding-tables: The topology derives a link from forwarding entries only where no neighbour protocol reports at its ports and nothing is in doubt, in the state derived, which never becomes confirmed

- **Status:** ⚪ superseded by ARC-forwarding-links-only-beyond-doubt
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-topology/`, `State` and the ports of `crates/core-model/src/topology.rs`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the state in the link list of `crates/adapter-rest/`, the tests of derived links in `crates/app/tests/`

## Context

G-9 asks: when the MAC tables of the switches are read, the system shall derive the links that no
neighbour protocol reports. API-forwarding-and-resolution-entries brings the forwarding entries,
API-endpoints-by-learned-mac the devices their MAC addresses name.

The maintainer decided on 2026-12-27 (point 2): G-9 derives links conservatively.

- It derives only where no neighbour protocol reports.
- It derives an endpoint at an access port, and a link between two switches over unambiguous
  uplinks.
- Each link carries the forwarding entries as evidence and is marked derived, never confirmed.
- In doubt, no link (Q-3).

The forces:

- **Q-3**: never overstate. A forwarding entry says that frames from a MAC address arrived at a
  port, not that a cable joins the two. A link of two switches is inferred from what neither
  table lacks.
- **G-8** and **G-17**: the states of a link, and a stale link at a device that did not answer.
- [ARC-hand-set-links-are-corrections §5](ARC-hand-set-links-are-corrections.md): a link set by
  hand wins at its ports. `ByHand` is a state, stored as a number without a new schema version.
- [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md): the
  topology reads the devices of the inventory of the same unit of work.
- In a tree of bridges whose forwarding tables are complete, two bridges are adjacent exactly
  where the sets of bridges each learns at the facing port are disjoint and together hold every
  other bridge. Lowekamp, O'Hallaron, and Gross gave this complement criterion. They also showed
  that it can still decide with tables that are not complete. This ADR uses the strict form alone:
  where a table lacks an entry, there is no link.
- An unmanaged switch between two managed ones learns nothing the system reads. Its two
  neighbours look adjacent.

The maintainer decided questions 2 and 3 of the spec with their limits (point 13), question 4
(point 14), and question 13 (point 16) on 2026-12-27, each by its recommendation a. After the
review of the plan, the maintainer decided on the same day:

- no switch link across a router, and shared links at an uplink the system cannot recognize, are
  known limits, named in the spec and in this ADR (point 13);
- a derived link whose end did not answer is `Stale`, as every link under G-17 (point 14);
- an endpoint that a queried switch has at an access port, and that another switch learned at a
  port it cannot recognize as an uplink, loses its link, its location, and its moves. That is a
  known limit too (Q-3, point 26).

## Decision

We will derive a link from forwarding entries only where no neighbour protocol reports at its
ports and nothing is in doubt.

**The state.**

1. `State` of `core-model` must have the value `Derived`: the link rests on forwarding entries
   alone.
   - A derived link must never be confirmed, one-sided, or in conflict.
   - A derived link at a silent device must be `Stale`, by the rule of silence of
     [API-lists-in-force-by-order §6](API-lists-in-force-by-order.md).
   - `adapter-sqlite` must store it as a number of its own, without a new schema version.
   - The REST adapter must list it as `derived`.

**What the topology reads.**

2. `mod-topology` must read the lists in force of `topology.forwarding/1` through the function of
   `core-model` that selects them.
   - It must read the entries of the status `learned` alone.
   - It must find the device an entry's MAC address names by the lookup of `core-model`
     (API-endpoints-by-learned-mac §5), else as the endpoint that holds it as its `learned-mac`.
   - An entry whose MAC address names no device must give no link.
   - An entry whose `interface_index` resolves to no interface of its reporter must give no link.
3. A forwarding device is a device whose lists in force of `topology.forwarding/1` hold an
   observation that sets a MAC address.
4. A port of a forwarding device is an uplink where one of these holds:
   - a neighbour report of the device at that port is in force, of any protocol;
   - the device learned there a MAC address that names another forwarding device.

**The link of an endpoint.**

5. The topology must derive a link from a forwarding device A at its port p to a device E, where
   all of these hold:
   - A learned at p a MAC address that names E;
   - E is no forwarding device;
   - p is no uplink of A;
   - no forwarding device learned a MAC address of E at another port that is no uplink;
   - no forwarding device learned a MAC address of E at an `interface_index` that resolves to no
     interface of its own.

   The end at E must name no port.
6. Each device that clause 5 links at one port must count as a neighbour of that port.
   - A port with more than one such neighbour must be listed as shared.

**The link of two switches.**

7. The topology must link two forwarding devices, A at its port p and B at its port q,
   where all of these hold:
   - no neighbour report of A at p is in force, and none of B at q;
   - A learned at p a MAC address that names B, and B learned at q one that names A;
   - no forwarding device that A learned at p is one that B learned at q;
   - every forwarding device of the scope but A and B is one that A learned at p or B learned at
     q.
8. A port that clause 7 would link to more than one port must give no link of clause 7.

**What every derived link holds.**

9. The evidence of a derived link must be the forwarding entries its clause reads.
10. A link set by hand must win at its ports over a derived link, as
    [ARC-hand-set-links-are-corrections §5](ARC-hand-set-links-are-corrections.md) says of the
    links that reports derive.
11. A derived link must not stand beside a link that neighbour reports give between the same two
    devices.

**Out of scope:**

- the links of a resolution entry, which API-endpoints-by-learned-mac §10 excludes;
- the relaxed forms of the complement criterion, which decide with tables that are not complete;
- a link of a forwarding device to a device behind an unmanaged switch, beyond clause 6;
- the moves of an endpoint, which their own ADR decides;
- the VLAN of a link, which the entries carry as evidence.

## Latitude

- The order in which the topology lists derived links among the others. It needs no ADR.

## Alternatives considered

- **A basis field beside the state** (question 4 b) — a stale derived link would keep its marker.
  It adds a field to every link, the store, and the REST list. The evidence already names the
  entries, so a reader still tells a stale derived link apart.
- **A list of its own beside the links** (question 4 c) — the filter of the links by an end would
  miss them, and a security team would read two lists for one question.
- **A port with the MAC addresses of exactly one switch** (question 2 b) — simpler, but it finds no
  link between two switches with a third behind either.
- **A threshold of MAC addresses per port** (question 2 c) — a guess no test justifies. A port to
  a hypervisor holds as many MAC addresses as an uplink.
- **No endpoint link at a port of several endpoints** (question 3 b) — where each endpoint sits is
  not in doubt. The shared port already says that more than one sits behind it.
- **The link at the port of the later list** (question 13 b) — a flap or a loop would show as a
  move that did not happen.
- **The relaxed complement criterion** — it finds more links, at the cost of a rule this project
  cannot yet test against a real network. The strict form is the conservative start point 2 asks.

## Sources / Prior art

- Bruce Lowekamp, David R. O'Hallaron, and Thomas Gross, *Topology Discovery for Large Ethernet
  Networks*, SIGCOMM 2001, pages 237 to 248, <https://www.doi.org/10.1145/383059.383078>. Its
  abstract, at <https://conferences2.sigcomm.org/sigcomm/2001/p19.html>, says the method decides
  the connection of two bridges that share forwarding entries for as few as three hosts. This
  session read the abstract and secondary descriptions of its complement criterion, not the full
  text.
- RFC 4188 and RFC 4363, for what a learned entry says.
- ARC-hand-set-links-are-corrections, for a state stored as a number without a schema version.
- NeDi, compared as the specification allows, by its results in the same network once the
  recording of the Zyxel exists.

## Consequences

- Positive: links appear where no neighbour protocol runs, each marked derived and naming its
  entries.
- Positive: a table that lacks an entry gives no link, never a wrong one.
- Negative: two managed switches with an unmanaged one between them look adjacent. The link is
  derived, not confirmed, and the evidence names the entries.
- Negative: a network where one switch's table is incomplete gets no switch link across that
  switch.
- Negative: a scope that spans a router finds no switch link at all. Clause 7 asks for every
  forwarding device of the scope, and no MAC address crosses a router. The maintainer accepted it
  as a known limit on 2026-12-27 (point 13).
- Negative: a port that leads to another switch is no uplink by clause 4 where no neighbour report
  is in force there and the table holds no MAC address of a forwarding device there. That is so
  where the other switch is not queried, and where its own MAC address aged out or was never
  learned. Clause 5 reads such a port as an access port.
  - An endpoint that no other forwarding device learned at an access port is linked at that port,
    and the port is shared. An endpoint that ages out at its own switch first then moves to that
    port and back (ARC-moves-kept-by-the-topology).
  - An endpoint at an access port of a queried switch that is also learned at such a port is at
    two access ports. It gets no link, no location, and no move.
  - The maintainer accepted the limit on 2026-12-27 (points 13 and 26). The recording of the
    Zyxel shows how often it bites.
- Negative: a silent switch keeps its lists in force. An endpoint that moved away from it stays at
  two access ports, with no link and no move, until the switch answers.
- Follow-ups: the relaxed criterion, once a recording shows the strict one misses links; the
  comparison with NeDi in the same network.

## Enforcement

The tests of `crates/mod-topology/tests/forwarding.rs`, from generated observations and devices,
cite this ADR with `Verifies: ARC-links-derived-from-forwarding-tables`:

- `an_endpoint_learned_at_an_access_port_is_a_derived_link_with_its_entry_as_evidence` (clauses 1,
  2, 5, 9);
- `a_port_with_a_neighbour_report_gives_no_derived_link` (clause 4);
- `a_port_that_learned_another_switch_is_an_uplink_and_gives_no_endpoint_link` (clause 4);
- `a_device_with_an_empty_forwarding_list_is_no_forwarding_device` (clause 3);
- `two_endpoints_at_one_access_port_are_two_links_and_the_port_is_shared` (clause 6);
- `an_endpoint_at_two_access_ports_gives_no_link` (clause 5);
- `an_entry_whose_mac_names_no_device_gives_no_link` (clause 2);
- `an_entry_at_no_interface_of_its_reporter_gives_no_link` (clause 2);
- `an_entry_at_no_interface_counts_as_a_second_place_and_gives_no_link` (clause 5);
- `a_switch_known_by_a_self_entry_alone_makes_its_port_an_uplink` (clauses 2, 4);
- `a_static_or_self_entry_places_nothing` (clause 2);
- `two_switches_whose_facing_ports_learn_complementary_switches_are_a_derived_link` (clause 7);
- `a_switch_missing_from_both_facing_ports_gives_no_switch_link` (clause 7);
- `a_port_that_would_link_two_ports_gives_no_switch_link` (clause 8);
- `a_derived_link_at_a_silent_switch_is_stale` (clause 1);
- `a_link_set_by_hand_wins_over_a_derived_link_at_its_port` (clause 10);
- `two_devices_linked_by_reports_get_no_derived_link` (clause 11);
- `a_report_between_other_devices_leaves_the_derived_link` (clause 11).

The tests in `crates/app/tests/topology.rs`, against both adapters, cite this ADR. A derived link
stays listed and derived after a later batch derives the scope anew (clause 1). An HTTP test in
`crates/app/tests/rest.rs` cites it. The link list shows the state `derived` (clause 1).
