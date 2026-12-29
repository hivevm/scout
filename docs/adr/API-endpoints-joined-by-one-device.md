# API-endpoints-joined-by-one-device: The inventory founds an endpoint from each MAC address the forwarding and resolution entries name that no device holds, and continues it from its earlier results once the first device that lists it answers

- **Status:** 🟡 proposed
- **Date:** 2026-12-29
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-inventory/`, the identifier kinds and the rule of what names no device in `crates/core-model/src/kinds.rs`, the lookup of a device by its identifiers in `crates/core-model/`, `Device` of `crates/core-model/`, the device fields of `crates/adapter-sqlite/`, `crates/adapter-memory/`, and `crates/adapter-rest/`
- **Supersedes:** [API-endpoints-continued-by-their-device](API-endpoints-continued-by-their-device.md)

## Context

API-endpoints-continued-by-their-device decided the endpoint and its continuation. This ADR takes
over its clauses 1 to 7 and 9 to 11 word for word, under the same numbers. It changes clause 8
alone: clause 8 joins only an endpoint that no sighting of a query has joined yet, so a second
queried device founds a device of its own.

**What clause 8 joined.** Clause 8 of API-endpoints-continued-by-their-device joins the sighting
of a query to the endpoint whose `learned-mac` one of its interfaces lists, while that endpoint is
known by weak identifiers alone. A device that answers with no strong or medium identifier leaves
the endpoint known by weak identifiers alone after the join. So a second such device that lists
the same MAC address joins the same endpoint too, while the list that founded the endpoint is in
force. Two queried devices became one device by the `learned-mac` and their addresses alone.
`endpoint_for` of `crates/mod-inventory/src/identity.rs` decides it so, and the test
`a_second_device_known_by_weak_identifiers_alone_joins_the_same_endpoint` of
`crates/mod-inventory/tests/endpoints.rs` pins it. Round 2 of the review of
API-endpoints-continued-by-their-device found it. `docs/ARCHITECTURE.md` names it among the known
limits of `mod-inventory`.

The maintainer decided on 2026-12-29 that this join breaks two rules:

- It merges two devices by a weak identifier. G-5 and clause 8 of
  API-devices-merge-by-identifier-strength forbid it.
- It states a claim in doubt, that the two queried devices are one. Q-3 forbids it.

The forces of this change:

- The first queried device that lists the MAC address keeps the join. Its sighting is the first
  in the order of clause 4 of API-devices-merge-by-identifier-strength. Clause 11 already lets
  only the device whose sighting was seen first continue an earlier endpoint, so clauses 8 and 11
  pick the same device.
- The golden path `a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart`
  keeps a second device apart where the first is known by a strong or medium identifier. The
  changed clause 8 keeps a second device apart in the same way where the first is known by weak
  identifiers alone.
- Clause 11 continues only an earlier device known by weak identifiers alone, and one device
  once. It does not copy the join of clause 8, and the maintainer's decision names clause 8 only.
  Clause 11 reads as before.

**The decision this ADR carries over.** API-endpoints-continued-by-their-device took over clauses
1 to 10 of API-endpoints-by-learned-mac and added clause 11. API-endpoints-by-learned-mac decided
the endpoint: a device of the inventory, founded from a MAC address that a forwarding or
resolution entry names and no device holds, known by that MAC address as the weak identifier
`learned-mac`. The forces of that ADR stand:

- **G-5**: weak identifiers alone never merge two devices; every merge names its evidence.
- **Q-3**: never overstate. A MAC address a table names is the table's claim, not the device's.
- **G-13**: a merge or split by hand wins. An operator may merge an endpoint into a device.
- The kind `mac` is the base MAC address of a device, a medium identifier (clause 1 of
  API-devices-merge-by-identifier-strength). A MAC address learned by a switch is not that, so it
  has the weak kind `learned-mac`.
- A MAC address with the group bit set, the broadcast address, and a virtual MAC address of VRRP
  or HSRP name no single device.
- **Data protection**: the MAC addresses and resolved addresses of endpoints can be personal
  data. ARC-moves-kept-by-the-topology bounds the retention of their locations and moves.

**What clause 8 leaves.** Clause 8 joins the sighting of a query to the endpoint whose
`learned-mac` one of its interfaces lists. The join happens within one derivation, among the
sightings of the lists in force (clause 3). It holds only while the forwarding or resolution list
that founded the endpoint is still in force when the device first answers. A run is one pass over
the scope. Where the switch that learned the MAC address is read again in the run of the device's
first query, before or after the device, a changed forwarding list is stored anew
(API-lists-in-force-by-order). The list of the earlier run leaves force. The device's sighting of
that run holds the MAC address as its own (clause 5), so the endpoint's sighting of that run founds
nothing. The device gets an identifier of its own, and the endpoint's identifier ends. Its latest
location stays under the old identifier, marked left, and a move across that change is lost
(clause 2 of ARC-moves-kept-by-the-topology). The *Consequences* of API-endpoints-by-learned-mac
promise the opposite: "an endpoint that is later queried keeps its identifier and its history".

Rounds 1 and 2 of the review of ticket 02 of the spec endpoints-from-mac-and-arp-tables found
this limit, and the review of its ticket 07 found the move lost across the same change.
`docs/ARCHITECTURE.md` named both as known limits. The design revision of 2026-12-28 put three
options to the maintainer, and the maintainer chose (b) on 2026-12-28: the inventory continues the
endpoint from its earlier results.

The forces of the choice:

- A module may derive from its earlier results (clause 13 of API-derive-per-wave). Its results
  are a function of the observations and those results (its clause 14).
- A device keeps its identifier after the observations it was founded on are pruned (clause 14 of
  API-devices-merge-by-identifier-strength). An identifier continued from earlier results outlives
  the prune as every identifier does.
- `continued_by` of `crates/mod-inventory/src/names.rs` already continues an endpoint's identifier
  for the endpoint's own sighting of a later run, by the earlier device that holds its
  `learned-mac` (clause 6). Clause 11 reads the same earlier devices for the sighting of a query.
- The conditions of clause 8 keep a weak identifier from merging two devices. Clause 11 carries
  them over to the earlier devices: an earlier device known by weak identifiers alone, exactly one
  of them, the device of the sighting continuing no other earlier device, and no split by hand.
- The topology keys a latest location and a move by the device's identifier. An identifier that
  stays keeps the latest location and records the move, with no change to the topology.

## Decision

We will found an endpoint from each MAC address the entries name that no device holds, and
continue it once its device answers.

**The identifier.**

1. `core-model` must name the identifier kind `learned-mac`: a MAC address that a forwarding or a
   resolution entry names, in the form of the kind `mac`.
   - It is weak, as clause 1 of API-devices-merge-by-identifier-strength rates every other kind.
2. These MAC addresses must name no device:
   - an empty one;
   - the all-zero one;
   - one with the group bit set;
   - a virtual MAC address of VRRP or HSRP.
   - `core-model` must decide it in the one place that decides what names no device.

**The entries the inventory reads.**

3. The inventory must read the lists in force of `topology.forwarding/1` and `net.resolution/1`,
   through the function of `core-model` that selects them.
   - It must read a forwarding entry of the status `learned`.
   - It must read a resolution entry of the type `dynamic` or `static`.
   - It must read no other entry.
4. Each MAC address of such entries that clause 2 does not exclude must make one sighting of each
   run that names it.
   - Its subject is the identifier `learned-mac` of that MAC address.
   - Its evidence is the entries of that run that name the MAC address.
   - It is asked at no address.

**The lookup by a MAC address.**

5. A MAC address must name the device that holds it as its own, where exactly one device does.
   - A device holds a MAC address as its own where it holds it in one of these ways:
     - as a base MAC address or as a chassis ID;
     - as the MAC address of one of its interfaces;
     - by a forwarding entry of the status `self` in its own lists in force.
   - The sighting of clause 4 of such a MAC address must found no device and join no device.
   - Where several devices hold it as their own, it must name none of them, and found no device.
   - This is a lookup, not a merge of two devices.
   - `core-model` must hold this lookup, so that the topology finds the same device.

**The endpoint.**

6. A sighting of clause 4 whose MAC address no device holds as its own must join the device that
   holds it as its `learned-mac`.
   - It must join none where several devices hold it.
   - This is the recognition of a sighting, as clause 9 of API-devices-merge-by-identifier-strength
     recognizes one by its address. It merges no two devices.
7. A sighting of clause 4 whose MAC address no device holds, neither as its own nor as its
   `learned-mac`, must found a device, the endpoint.
   - Its identifier is its scope and its `learned-mac`, by the third case of clause 12 of
     API-devices-merge-by-identifier-strength.
   - It was first seen at the earliest time of its entries.
8. A sighting of a query must join the endpoint whose `learned-mac` one of the sighting's
   interfaces lists as its MAC address, where all of these hold:
   - clauses 5, 6, and 9 of API-devices-merge-by-identifier-strength join the sighting to no
     device;
   - exactly one endpoint holds that MAC address;
   - no split by hand keeps the two apart;
   - that endpoint is known by weak identifiers alone;
   - no sighting of a query has joined that endpoint yet, in the order of clause 4 of
     API-devices-merge-by-identifier-strength.

   The endpoint keeps its identifier, by clause 14 of API-devices-merge-by-identifier-strength.

**The addresses of a MAC address.**

9. Each device must list the addresses that the resolution entries of clause 3 resolve to its MAC
   addresses.
   - Its MAC addresses are those it holds as its own by clause 5, and its `learned-mac` where no
     device holds that MAC address as its own.
   - It must list each with its MAC address and its evidence.
   - It must list them apart from the addresses it holds.
   - Such an address must recognize no device, by clause 9 of
     API-devices-merge-by-identifier-strength or any other.
   - It must list an address outside the allowed ranges of its scope too.
   - A device must list such an address only while a resolution entry in force resolves it.
10. A resolution entry must make no link.

**The endpoint in the earlier results.**

11. A sighting of a query must continue the identifier of an earlier device of the inventory's
    earlier results, where all of these hold:
    - one of the sighting's interfaces lists as its MAC address the `learned-mac` of that earlier
      device;
    - exactly one earlier device holds a MAC address of the sighting's interfaces as its
      `learned-mac`;
    - that earlier device is known by weak identifiers alone;
    - the device that the sighting joins or founds continues the identifier or an alias of no
      other earlier device;
    - no split by hand keeps the device that the sighting joins or founds and that earlier
      device apart.

    Where the sightings of several devices meet these conditions for one earlier device, only
    the device whose sighting was seen first must continue it. The others must found or keep
    devices of their own. This is the order of clause 4 of
    API-devices-merge-by-identifier-strength.

    The device of the sighting keeps that identifier, by clause 14 of
    API-devices-merge-by-identifier-strength. The inventory must continue it also where the list
    that founded the endpoint is no longer in force. This continues an identifier and merges no two
    devices.

**Out of scope:**

- the links of an endpoint and its moves, which their own ADRs decide;
- a device that queries a resolved address, which G-2 does not ask for;
- private MAC addresses that a phone or laptop changes. Each is an endpoint of its own;
- an endpoint that a device later shows to be itself by a strong or medium identifier, where
  neither clause 8 nor clause 11 joins them. The two stay apart, and the operator merges them by
  hand (G-13);
- how a correction by hand names an endpoint, which clause 18 of
  API-devices-merge-by-identifier-strength already decides;
- what a split by hand of an endpoint from the device that holds its MAC address means for the
  later sightings of that MAC address.

## Latitude

- The field name and the shape of the resolved addresses on a device, in the core and in the
  REST list. They need no ADR.

## Alternatives considered

The alternatives of the join of clause 8 as this ADR words it:

- **The join stays as clause 8 of API-endpoints-continued-by-their-device words it.**
  `docs/ARCHITECTURE.md` would keep naming the limit, and the operator would split by hand
  (G-13). Two queried devices would stay one device by a weak identifier, against G-5 and Q-3.
- **Neither device joins the endpoint once a second one lists its MAC address.** The first device
  would lose the endpoint's identifier and its history on a later sighting of another device. The
  order of clause 4 of API-devices-merge-by-identifier-strength already decides which sighting
  comes first, and clause 11 continues by the same order.
- **The second device joins and names a conflict.** Clause 7 of
  API-devices-merge-by-identifier-strength names a conflict of a shared strong or medium
  identifier. A `learned-mac` is weak, so it names none.
- **Clause 11 changed alike.** Clause 11 can move the identifier where a clock runs behind: the
  second device continues it, and the first gets a new one. It continues one device once and
  merges no two devices. The maintainer's decision names clause 8 only, so clause 11 reads as
  before.

The alternatives of the continuation, clause 11:

- **(a) The founding reads the stored lists, not only those in force.** The endpoint would stand
  for a MAC address from the earliest stored entry that named it, while that entry is stored. It
  reads lists that are no longer in force, against clause 3. It ends once the prune deletes that
  entry, which round 2 of the review of ticket 02 found of the same reading. Clause 11 reads the
  earlier results instead, which outlive the prune.
- **(c) The limit stays.** `docs/ARCHITECTURE.md` would keep naming it, and the operator would merge
  by hand (G-13). The case is common, since a run reads the switch again in the run of the device's
  first query. The *Consequences* of API-endpoints-by-learned-mac would keep promising what the
  inventory does not do, and every move across the change would be lost.
- **Clause 8 reworded to read the earlier results, in place of a clause 11.** It would
  decide the same continuation. API-endpoints-continued-by-their-device kept clause 8 as it
  read and added clause 11 instead. So the tests and the citations of clause 8 kept their
  meaning, and its acceptance moved each citation to the same clause number.

The alternatives of clauses 1 to 10, as API-endpoints-by-learned-mac weighed them:

- **The kind `mac`, medium** — a MAC address that a switch learned would then merge two devices
  alone, against G-5.
- **An entity of its own beside the devices** — it gives a security team two lists to correlate,
  the problem the specification names.
- **A placeholder of the topology** — a placeholder names an end of a link, not an inventory. An
  endpoint seen only in a resolution table would then not exist.
- **An endpoint beside the device that holds the MAC address** — one device shown twice.
- **Recognition of a queried endpoint by its resolved address** — a stale resolution entry would
  hand an endpoint's history to whichever device took its address.
- **The resolved addresses among the addresses a device holds** — clause 9 of
  API-devices-merge-by-identifier-strength would then recognize a device by an address that a
  router claims, which overstates (Q-3).
- **A superseding ADR of API-devices-merge-by-identifier-strength** — it would move every citation
  of 22 clauses that do not change.

## Sources / Prior art

- API-endpoints-by-learned-mac, its *Decision*, its *Consequences*, and its sources: RFC 7042,
  section 2.1, <https://www.rfc-editor.org/rfc/rfc7042.txt>, for the group bit and the
  documentation range of MAC addresses the tests use; RFC 5798 (VRRP) and RFC 2281 (HSRP), for the
  virtual MAC addresses.
- API-devices-merge-by-identifier-strength, its clauses 1, 8, 9, 12, 14, and 22.
- API-derive-per-wave, its clauses 10 to 15, for the earlier results a module derives from.
- `continued_by` and `Earlier` of `crates/mod-inventory/src/names.rs`, and `endpoint_for` of
  `crates/mod-inventory/src/identity.rs`, as they stand at the proposal.
- The ticket an-endpoint-keeps-its-identifier-when-its-device-answers of the design revision of
  2026-12-28, and the two backlog entries it was made from.
- API-endpoints-continued-by-their-device, its *Decision*, and round 2 of its review, for the
  join of clause 8.
- The ticket a-second-queried-device-founds-its-own-device of the design revision of 2026-12-29,
  and the backlog entry it was made from.
- G-5 and Q-3 of `docs/SPECIFICATION.md`, and clause 8 of
  API-devices-merge-by-identifier-strength, for the maintainer's decision of 2026-12-29.
- The test `a_second_device_known_by_weak_identifiers_alone_joins_the_same_endpoint` of
  `crates/mod-inventory/tests/endpoints.rs`, as it stands at the proposal.

## Consequences

- Positive: a security team finds every MAC address in the network in the one list of devices,
  with its addresses and its evidence.
- Positive: an endpoint that is later queried keeps its identifier and its history where
  clause 8 or clause 11 holds, also where the switch that learned it is read again in the
  run of the device's first query.
- Positive: the latest location and the moves follow the kept identifier, so a move across the
  device's first query is kept (G-7). The topology does not change.
- Negative: a network of private MAC addresses gives many endpoints that are one device each day.
- Negative: an endpoint that a queried device turns out to be by a serial number stays a second
  device until a merge by hand.
- Negative: two queried devices that list one MAC address, such as a clone, a bond, or a pair of
  high availability, continue the endpoint once. The second stays a device of its own (clauses 8
  and 11).
- Negative: a device already known before it lists the MAC address of an endpoint does not
  continue the endpoint. While the list that founded the endpoint is in force, the two stay
  apart until a merge by hand, as clause 8 keeps them apart. Once that list is no longer in
  force, the endpoint's identifier ends, and a move across that change is lost. The same
  holds where a split by hand or a second earlier endpoint keeps clause 11 from applying.
  A device founded in the same derivation counts as not known before.
- Negative: a device known by weak identifiers alone that joined an endpoint by clause 8, and
  answers later at an address it held not before, founds a second device while the list that
  founded the endpoint is in force. Every device known by weak identifiers alone does so at a new
  address (G-5), and the operator merges the two by hand (G-13). Where a clock that runs behind
  stamps a second device's sighting before every sighting of the first, the second joins the
  endpoint and the first founds a device of its own.
- Negative: an endpoint is a device, and pruning deletes no device (API-derive-per-wave §8). Its
  MAC address stays listed after the endpoint left every table. Its resolved addresses go with their
  entries. The resolution list of a router that is silent or no longer asked stays in force, so
  the addresses it resolves stay listed until it answers again. The data protection constraint
  bounds its locations and moves, not the endpoint.
  - The maintainer accepted this on 2026-12-27 as a named limit of the spec.
  - Removing a device needs a decision of its own before the system runs in a network of
    personal devices. The backlog holds it.
- Follow-ups: whether discovery queries resolved addresses; the removal of a device no longer
  seen; what a split by hand of an endpoint from its device means for the later sightings of its
  MAC address, which the backlog holds; the known limits of `mod-inventory` and `mod-topology` in
  `docs/ARCHITECTURE.md`, from which the implementation of clause 8 drops the second device that
  joins an endpoint a first device joined.

## Enforcement

The tests of `crates/mod-inventory/tests/endpoints.rs` cite this ADR with
`Verifies: API-endpoints-joined-by-one-device`:

- `a_learned_mac_address_no_device_holds_founds_an_endpoint` (clauses 1, 4, 7);
- `the_same_learned_mac_address_in_a_later_run_stays_one_endpoint` (clause 6);
- `a_group_or_virtual_router_mac_address_founds_no_endpoint` (clause 2);
- `only_learned_forwarding_entries_and_dynamic_or_static_resolution_entries_count` (clause 3);
- `a_mac_address_a_device_holds_as_its_own_founds_no_endpoint` (clause 5);
- `a_mac_address_two_devices_hold_as_their_own_names_neither` (clause 5);
- `an_endpoint_that_answers_with_its_mac_address_keeps_its_identifier` (clause 8);
- `an_endpoint_split_by_hand_from_a_device_stays_apart` (clause 8);
- `a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart` (clause 8);
- `a_second_device_known_by_weak_identifiers_alone_founds_its_own_device` (clause 8), which the
  pin `a_second_device_known_by_weak_identifiers_alone_joins_the_same_endpoint` becomes;
- `a_device_lists_the_addresses_resolved_to_its_mac_address_apart_from_its_own` (clause 9);
- `a_resolved_address_recognizes_no_device` (clause 9);
- `a_resolved_address_goes_with_its_entry` (clause 9);
- `a_queried_device_lists_the_addresses_resolved_to_its_interfaces_mac_address` (clause 9);
- `an_endpoint_whose_mac_address_a_device_holds_as_its_own_lists_no_resolved_address` (clause 9);
- `the_endpoints_of_the_same_entries_get_the_same_identifiers` (clause 7, with clause 13 of
  API-devices-merge-by-identifier-strength);
- `an_endpoint_whose_device_answers_after_its_switch_in_a_new_list_keeps_its_identifier`
  (clause 11);
- `an_endpoint_whose_device_answers_before_its_switch_in_a_new_list_keeps_its_identifier`
  (clause 11);
- `a_device_known_before_it_lists_an_endpoints_mac_address_does_not_continue_it` (clause 11);
- `a_query_whose_interfaces_name_two_earlier_endpoints_continues_neither` (clause 11);
- `an_endpoint_split_by_hand_from_its_device_is_not_continued_in_a_later_run` (clause 11);
- `an_endpoint_split_by_hand_from_one_address_of_its_device_is_not_continued_by_another`
  (clause 11);
- `a_second_device_that_lists_a_continued_endpoints_mac_address_in_a_new_list_stays_apart`
  (clause 11);
- `two_devices_that_first_answer_in_the_run_of_a_new_list_continue_the_endpoint_once`
  (clause 11).

A test of `core-model` cites this ADR. It holds the lookup of clause 5 and the rule of clause 2.

The test `a_resolution_entry_makes_no_link` of `crates/mod-topology/tests/forwarding.rs` cites this
ADR (clause 10).

The test `an_endpoint_kept_across_its_devices_first_query_records_its_move` of
`crates/mod-topology/tests/moves.rs` cites ARC-moves-kept-by-the-topology. It pins that the
topology keeps the latest location and records the move of an identifier that stays, which
clause 11 gives it. It passed before clause 11 was implemented, since `mod-topology` reads the
devices it is handed.

**Not mechanically decidable:** that the inventory reads the entries through the function that
selects the lists in force (clause 3). A copy may look like anything. Review reads the module, as
API-lists-in-force-by-order asks.
