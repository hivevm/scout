# ARC-forwarding-links-only-beyond-doubt: The topology derives a link from forwarding entries only where no neighbour protocol reports at its ports, from either side, and nothing is in doubt at either end, in the state derived, which never becomes confirmed

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-topology/`, `State` and the ports of `crates/core-model/src/topology.rs`, the state of a link in `crates/adapter-sqlite/` and `crates/adapter-memory/`, the state in the link list of `crates/adapter-rest/`, the tests of links of forwarding entries in `crates/app/tests/`
- **Supersedes:** [ARC-links-derived-from-forwarding-tables](ARC-links-derived-from-forwarding-tables.md)

## Context

ARC-links-derived-from-forwarding-tables decided how the topology derives a link from forwarding
entries (G-9). This ADR takes over its clauses 1 to 11 under the same numbers. It changes these:

- clause 4 gains a third bullet: a port that a report of another device names is an uplink;
- clause 6 gains a bullet: the two switches of a link of clause 7 are neighbours of each other's
  port;
- clause 7 gains a bullet: an entry at no interface of A or of B is doubt;
- clause 7's first bullet bars a port that a report of another device names, too;
- the *Enforcement* names the tests that the work on that ADR added, and the tests of the four
  changes above.

Every other clause stands word for word, but for one term. The glossary gives "derived link" its
wide sense, any link the topology derives, of reports or of forwarding entries. It calls the narrow
one "a link in the state derived". The maintainer decided it on 2026-12-28 (Q3 (a) of the triage of
that day). ARC-links-derived-from-forwarding-tables used "derived link" in its narrow sense. This
ADR calls a link of clause 5 or clause 7 "a link of forwarding entries". Its state is `Derived`, or
`Stale` at a silent device (clause 1). A stale link of forwarding entries is not in the state
derived, yet its endpoint keeps its latest location at that port, as the *Consequences* of
ARC-moves-kept-by-the-topology say of a silent switch. Where that ADR's text read "derived link",
this ADR reads "link of forwarding entries". The rules do not change by it.

The forces of ARC-links-derived-from-forwarding-tables stand:

- **G-9**: the system derives the links that no neighbour protocol reports, where the tables leave
  no doubt about them. The maintainer decided on 2026-12-27 (point 2) that G-9 derives links
  conservatively: only where no neighbour protocol reports, an endpoint at an access port and a
  link of two switches over unambiguous uplinks, each marked derived and never confirmed, and in
  doubt, no link.
- **Q-3**: never overstate. A forwarding entry says that frames from a MAC address arrived at a
  port, not that a cable joins the two. A link of two switches is inferred from what neither
  table lacks.
- **G-8** and **G-17**: the states of a link, and a stale link at a device that did not answer.
- [ARC-hand-set-links-are-corrections §5](ARC-hand-set-links-are-corrections.md): a link set by
  hand wins at its ports.
- [ARC-topology-derives-after-the-inventory](ARC-topology-derives-after-the-inventory.md): the
  topology reads the devices of the inventory of the same unit of work.
- In a tree of bridges whose forwarding tables are complete, two bridges are adjacent exactly
  where the sets of bridges each learns at the facing port are disjoint and together hold every
  other bridge. Lowekamp, O'Hallaron, and Gross gave this complement criterion. This ADR uses the
  strict form alone: where a table lacks an entry, there is no link.
- An unmanaged switch between two managed ones learns nothing the system reads. Its two
  neighbours look adjacent.

The known limits that ARC-links-derived-from-forwarding-tables named stand: no switch link across
a router, shared links at an uplink the system cannot recognize, a link of forwarding entries
whose end did not answer is `Stale`, and an endpoint learned at two access ports loses its link,
its location, and its moves (points 13, 14, and 26 of 2026-12-27).

**An entry at no interface of its reporter.** Clause 5 counts an entry whose `interface_index`
resolves to no interface of its reporter as doubt: the endpoint it names gets no link. Clause 7 of
ARC-links-derived-from-forwarding-tables reads "A learned at p", so such an entry put the
forwarding device it names at no port and in neither set of clause 7. It can make the cover fail,
and it can make disjointness pass. The review of ticket 05 of the spec
endpoints-from-mac-and-arp-tables showed it, in documentation values:

- switch A at `192.0.2.1` learned B at its port 1, and C at an interface A does not have;
- B at `192.0.2.2` learned A and C at its port 2;
- C at `192.0.2.3` learned A and B at its port 1;
- the topology derives the link A1–B2. With the same entry of C at A's port 1, it derives no link,
  since the two sets then share C.

So an entry that does not resolve turns "no link" into a link, against Q-3. The entry says that A
learned C at some port of A, p or another:

- where B learned C at q, C at p breaks disjointness, and C at another port leaves the link;
- where B did not learn C at q, C at p completes the cover, and C at another port breaks it.

So the tables decide no link of A while the entry stands. The dispatcher decided on 2026-12-28
(point 38 (3)) that such an entry counts as doubt for clause 7 as for clause 5. Point 38 (3) names
the forwarding device the entry names. That device, C, gets no link in the example anyway, and the
link A1–B2 would stay. This ADR bars the reporter instead: clause 7 gains the doubt for an entry of
A or of B, the two devices whose sets it reads. So it reads point 38 (3) against its wording, since
only the bar of the reporter meets criterion 3 of ticket 11 of the triage of 2026-12-28: no link of
two switches. The maintainer confirmed this reading on 2026-12-28 (answer 11 (b)).

**The neighbours of a link of two switches.** Clause 6 of ARC-links-derived-from-forwarding-tables
names only the devices clause 5 links. The code makes each switch of a link of clause 7 a neighbour
of the other's port too. The dispatcher kept that on 2026-12-28 (point 38 (4)), and clause 6 gains
the bullet.

**A port that another device reports.** Clause 4 of ARC-links-derived-from-forwarding-tables made
a port an uplink where a neighbour report of the device itself is in force at that port, or where
the device learned another forwarding device there. A report of another device that names the port
as the port of its neighbour made it no uplink. The review of ticket 03 of the same spec showed it,
in documentation values:

- switch B at `192.0.2.2` reports by LLDP switch A at `192.0.2.1`, at A's port `ge5`;
- A reports no neighbour, and learned the endpoint E, `00:00:5e:00:53:01`, at `ge5`;
- the topology lists the one-sided link from B to A's `ge5`, and beside it a link of forwarding
  entries from A's `ge5` to E.

The title of ARC-links-derived-from-forwarding-tables promises a link "only where no neighbour
protocol reports at its ports", and a neighbour protocol reports at `ge5`, from B's side. Clause 4
gains the third bullet. The topology already resolves the port a report names at its far end, for
the report's own link.

The same gap stands at a link of two switches. Switch D reports A as its neighbour at A's port p, A
reports nothing, and A's p and B's q are complementary. Clause 7 of
ARC-links-derived-from-forwarding-tables read only the reports of A at p and of B at q, so the
topology listed the one-sided link from D to A's p and, at the same port, a link of clause 7 from
A's p to B's q. A neighbour report names the device its reporter takes for the next one at that
port. D's report and the tables then name two devices at A's p, and the topology cannot tell which
faces it: that is doubt in the sense of Q-3. Clause 11 already drops the case where the reporter is
A or B. The maintainer decided on 2026-12-28 (answer 11 (a)) that a report of a third device bars
the link of clause 7 at the port it names, too, so that the title's "from either side" holds for
every link of forwarding entries. Clause 7's first bullet therefore excludes each port that the
first or the third bullet of clause 4 makes an uplink.

The maintainer decided on 2026-12-28 (Q5 (b) of the triage of that day) that one superseding ADR
carries all four parts. Answer 11 (a) widened it by the bar of clause 7.

## Decision

We will derive a link from forwarding entries only where no neighbour protocol reports at its
ports and nothing is in doubt.

A link of forwarding entries is a link that clause 5 or clause 7 derives.

**The state.**

1. `State` of `core-model` must have the value `Derived`: the link rests on forwarding entries
   alone.
   - A link of forwarding entries must never be confirmed, one-sided, or in conflict.
   - A link of forwarding entries at a silent device must be `Stale`, by the rule of silence of
     [API-lists-in-force-by-order §6](API-lists-in-force-by-order.md).
   - `adapter-sqlite` must store it as a number of its own, without a new schema version.
   - The REST adapter must list it as `derived`.

**What the topology reads.**

2. `mod-topology` must read the lists in force of `topology.forwarding/1` through the function of
   `core-model` that selects them.
   - It must read the entries of the status `learned` alone.
   - It must find the device an entry's MAC address names by the lookup of `core-model`
     (API-endpoints-continued-by-their-device §5), else as the endpoint that holds it as its
     `learned-mac`.
   - An entry whose MAC address names no device must give no link.
   - An entry whose `interface_index` resolves to no interface of its reporter must give no link.
3. A forwarding device is a device whose lists in force of `topology.forwarding/1` hold an
   observation that sets a MAC address.
4. A port of a forwarding device is an uplink where one of these holds:
   - a neighbour report of the device at that port is in force, of any protocol;
   - the device learned there a MAC address that names another forwarding device;
   - a neighbour report of another device names the device as its neighbour at that port. The
     report is in force, of any protocol. The port it names resolves to an interface of the
     device.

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
   - Each of the two forwarding devices that clause 7 links must count as a neighbour of the
     other's port.
   - A port with more than one such neighbour must be listed as shared.

**The link of two switches.**

7. The topology must link two forwarding devices, A at its port p and B at its port q,
   where all of these hold:
   - p is no uplink of A, and q no uplink of B, by the first or the third bullet of clause 4;
   - A learned at p a MAC address that names B, and B learned at q one that names A;
   - no forwarding device that A learned at p is one that B learned at q;
   - every forwarding device of the scope but A and B is one that A learned at p or B learned at
     q;
   - neither A nor B learned a MAC address that names another forwarding device at an
     `interface_index` that resolves to no interface of its own.
8. A port that clause 7 would link to more than one port must give no link of clause 7.

**What every link of forwarding entries holds.**

9. The evidence of a link of forwarding entries must be the forwarding entries its clause reads.
10. A link set by hand must win at its ports over a link of forwarding entries.
    [ARC-hand-set-links-are-corrections §5](ARC-hand-set-links-are-corrections.md) says the same
    of the links that reports derive.
11. A link of forwarding entries must not stand beside a link that neighbour reports give between
    the same two devices.

**Out of scope:**

- the links of a resolution entry, which API-endpoints-continued-by-their-device §10 excludes;
- the relaxed forms of the complement criterion, which decide with tables that are not complete;
- a link of a forwarding device to a device behind an unmanaged switch, beyond clause 6;
- the moves of an endpoint, which their own ADR decides;
- the VLAN of a link, which the entries carry as evidence.

## Latitude

- The order in which the topology lists links of forwarding entries among the others. It needs no
  ADR.

## Alternatives considered

The alternatives of the doubt of clause 7:

- **The doubt for the forwarding device the entry names alone** — C, in the example, would get no
  link of clause 7. C gets none there anyway, and the link A1–B2 stays. The entry is doubt about
  A's sets, so it is doubt for A's links.
- **The entry at every port of its reporter** — C would be in the set of each port of A. The cover
  of A1–B2 would then hold where B did not learn C, and give a link the tables do not show.
- **The entry ignored, as before** — it turns "no link" into a link, against Q-3.

The alternatives of the uplink:

- **The far port's limit kept** — a port that a report names from the other side would keep a link
  of forwarding entries, against the title's promise. An endpoint behind a switch that only its
  neighbour reports would sit at that switch's uplink.
- **A report of another device bars clause 5 alone** — a link of two switches would stand at a
  port that a third device reports, against Q-3.

The alternatives of clauses 1 to 11, as ARC-links-derived-from-forwarding-tables weighed them:

- **A basis field beside the state** (question 4 b) — a stale link of forwarding entries would keep
  its marker. It adds a field to every link, the store, and the REST list. The evidence already
  names the entries, so a reader still tells a stale link of forwarding entries apart.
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

- ARC-links-derived-from-forwarding-tables, its *Decision*, *Consequences*, and *Enforcement*.
- Bruce Lowekamp, David R. O'Hallaron, and Thomas Gross, *Topology Discovery for Large Ethernet
  Networks*, SIGCOMM 2001, pages 237 to 248, <https://www.doi.org/10.1145/383059.383078>. Its
  abstract, at <https://conferences2.sigcomm.org/sigcomm/2001/p19.html>, says the method decides
  the connection of two bridges that share forwarding entries for as few as three hosts. The
  session of ARC-links-derived-from-forwarding-tables read the abstract and secondary descriptions
  of its complement criterion, not the full text.
- RFC 4188 and RFC 4363, for what a learned entry says.
- ARC-hand-set-links-are-corrections, for a state stored as a number without a schema version.
- NeDi, compared as the specification allows, by its results in the same network once the
  recording of the Zyxel exists.
- The reviews of tickets 03 and 05 of the spec endpoints-from-mac-and-arp-tables, and the two
  backlog entries they left, which ticket 11 of the triage of 2026-12-28 took up.
- `placed` and `joined` of `crates/mod-topology/src/forwarding.rs`, and `reported_ports` of
  `crates/mod-topology/src/lib.rs`, as they stand at the proposal.
- The glossary's *Link*, *Location*, and *Uplink*, as the triage of 2026-12-28 left them.

## Consequences

- Positive: links appear where no neighbour protocol runs, each marked derived and naming its
  entries.
- Positive: a table that lacks an entry gives no link, never a wrong one. An entry at no interface
  of its reporter no longer turns "no link" into a link of two switches.
- Positive: a port that a neighbour protocol reports from either side gives no link of forwarding
  entries.
- Positive: an endpoint learned at such a port and at one access port is no longer at two access
  ports. It gets its link at the access port.
- Negative: a switch with one entry at no interface of its own that names another forwarding
  device gets no link of clause 7 at any port. A port of another switch that would face it gets
  none either.
- Negative: a report of a silent device stays in force and keeps the port it names an uplink. An
  endpoint at that port gets no link, and the port no link of clause 7, until the report leaves
  force.
- Negative: a report names a port that does not face its reporter where a switch between
  them passes the frames of the neighbour protocol on. The link of two switches at that port
  is true and gets no link of clause 7.
- Negative: a report of another device whose port resolves to no interface of the device it
  names makes no port an uplink. A link of forwarding entries may stand at the port the
  report means.
- Negative: an endpoint whose latest location is at a port that this ADR makes an uplink leaves
  it, or moves, at the first derivation after the change.
- Negative: two managed switches with an unmanaged one between them look adjacent. The link is
  derived, not confirmed, and the evidence names the entries.
- Negative: a network where one switch's table is incomplete gets no switch link across that
  switch.
- Negative: a scope that spans a router finds no switch link at all. Clause 7 asks for every
  forwarding device of the scope, and no MAC address crosses a router. The maintainer accepted it
  as a known limit on 2026-12-27 (point 13).
- Negative: a port that leads to another switch is no uplink by clause 4 where no neighbour report
  names it, from either side, and the table holds no MAC address of a forwarding device there.
  That is so where the other switch is not queried and reports nothing, and where its own MAC
  address aged out or was never learned. Clause 5 reads such a port as an access port.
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
cite this ADR with `Verifies: ARC-forwarding-links-only-beyond-doubt`:

- `an_endpoint_learned_at_an_access_port_is_a_link_in_the_state_derived_with_its_entry_as_evidence`
  (clauses 1, 2, 5, 9);
- `a_port_with_a_neighbour_report_gives_no_link_of_forwarding_entries` (clause 4);
- `a_port_that_learned_another_switch_is_an_uplink_and_gives_no_endpoint_link` (clause 4);
- `a_port_another_device_reports_at_is_an_uplink_and_gives_no_endpoint_link` (clause 4);
- `a_device_with_an_empty_forwarding_list_is_no_forwarding_device` (clause 3);
- `two_endpoints_at_one_access_port_are_two_links_and_the_port_is_shared` (clause 6);
- `the_switches_of_a_switch_link_are_neighbours_of_each_others_port` (clause 6);
- `an_endpoint_at_two_access_ports_gives_no_link` (clause 5);
- `an_entry_whose_mac_names_no_device_gives_no_link` (clause 2);
- `an_entry_at_no_interface_of_its_reporter_gives_no_link` (clause 2);
- `an_entry_at_no_interface_counts_as_a_second_place_and_gives_no_link` (clause 5);
- `a_switch_that_learned_its_own_mac_address_keeps_the_endpoint_at_that_port` (clause 5);
- `a_switch_known_by_a_self_entry_alone_makes_its_port_an_uplink` (clauses 2, 4);
- `a_static_or_self_entry_places_nothing` (clause 2);
- `a_resolution_entry_makes_no_link` (clause 2);
- `two_entries_of_one_endpoint_at_one_port_give_one_link_with_both_as_evidence` (clause 9);
- `two_switches_whose_facing_ports_learn_complementary_switches_are_a_link_in_the_state_derived`
  (clause 7);
- `a_facing_port_with_a_neighbour_report_gives_no_switch_link` (clauses 4, 7, 11);
- `a_facing_port_a_third_device_reports_at_gives_no_switch_link` (clauses 4, 7);
- `a_switch_missing_from_both_facing_ports_gives_no_switch_link` (clause 7);
- `an_entry_at_no_interface_of_a_facing_switch_gives_no_switch_link` (clause 7);
- `a_port_that_would_link_two_ports_gives_no_switch_link` (clause 8);
- `a_link_of_forwarding_entries_at_a_silent_switch_is_stale` (clause 1);
- `a_switch_link_at_a_silent_switch_is_stale` (clause 1);
- `a_link_set_by_hand_wins_over_a_link_of_forwarding_entries_at_its_port` (clause 10);
- `a_link_set_by_hand_at_the_far_port_wins_over_a_switch_link` (clause 10);
- `a_port_keeps_its_endpoints_as_neighbours_where_a_link_set_by_hand_wins` (clauses 6, 10);
- `a_port_gains_no_neighbour_where_reports_drop_the_link_in_the_state_derived` (clauses 6, 11);
- `two_devices_linked_by_reports_get_no_link_of_forwarding_entries` (clause 11);
- `a_report_between_other_devices_leaves_the_link_of_forwarding_entries` (clause 11);
- `a_report_between_two_switches_at_other_ports_drops_their_switch_link` (clause 11).

The tests in `crates/app/tests/topology.rs`, against both adapters, cite this ADR. A link of
forwarding entries stays listed and derived after a later batch derives the scope anew (clause 1).
An HTTP test in `crates/app/tests/rest.rs` cites it. The link list shows the state `derived`
(clause 1). A test of a run in `crates/app/tests/run.rs` cites it. Each endpoint of the
simulator's network gets one link in the state derived, and no two devices that LLDP reports get
one (clauses 5, 11).
