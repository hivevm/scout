# API-endpoints-by-learned-mac: The inventory founds an endpoint from each MAC address the forwarding and resolution entries name that no device holds, known by that MAC address as a weak identifier

- **Status:** ⚪ superseded by API-endpoints-continued-by-their-device
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-inventory/`, the identifier kinds and the rule of what names no device in `crates/core-model/src/kinds.rs`, the lookup of a device by its identifiers in `crates/core-model/`, `Device` of `crates/core-model/`, the device fields of `crates/adapter-sqlite/`, `crates/adapter-memory/`, and `crates/adapter-rest/`

## Context

The spec endpoints-from-mac-and-arp-tables serves G-9, G-10, and G-7. The forwarding and
resolution entries of API-forwarding-and-resolution-entries name MAC addresses of devices that are
never queried: printers, phones, workstations, cameras. G-7 speaks of an *endpoint* that moves,
G-10 of linking each MAC address to its IP addresses.

The maintainer decided on 2026-12-27 (point 1): an endpoint is a device of the inventory, with its
MAC address as a weak identifier. G-5 and API-devices-merge-by-identifier-strength hold: a MAC
address alone never merges two devices. There is no entity of its own.

The forces:

- **G-5**: weak identifiers alone never merge two devices; every merge names its evidence.
- **Q-3**: never overstate. A MAC address a table names is the table's claim, not the device's.
- **G-13**: a merge or split by hand wins. An operator may merge an endpoint into a device.
- API-devices-merge-by-identifier-strength rates the kind `mac` as the base MAC address of a
  device, a medium identifier (its clause 1). A MAC address learned by a switch is not that. It
  needs a kind of its own, which its clause 1 rates weak as "every other kind".
- That ADR recognizes a sighting by an address it was asked at (its clause 9). An endpoint is asked
  at no address. Without a rule of its own, each run founds it anew (its clause 11).
- That ADR reads a placeholder found by a weak identifier as a lookup, not a merge (its clause
  22, the maintainer's reading of G-5 on 2026-12-26). An entry that names a MAC address a device
  holds is the same kind of lookup.
- A MAC address with the group bit set, the broadcast address, and a virtual MAC address of VRRP
  or HSRP name no single device.
- A device lists the addresses its own answer lists, and an address it only lists recognizes no
  device (that ADR's clause 8). An address a router resolves is a third party's claim.
- That ADR is accepted. This ADR adds clauses beside its clauses 9, 21, and 22. It changes none
  of them (question 15 of the spec).
- **Data protection**: the specification's constraint, as the maintainer extended it on
  2026-12-27 (point 9), says that the MAC addresses and resolved addresses of endpoints can be
  personal data. It bounds the retention of their locations and moves, which
  ARC-moves-kept-by-the-topology decides. It names no retention of an endpoint itself.
- The maintainer decided on 2026-12-27 that an endpoint itself is never removed, a named limit
  of the spec, and that its resolved addresses go with their entries (points 22 and 25).

The maintainer decided questions 8, 9, 10, 11, and 15 of the spec on 2026-12-27, each by its
recommendation a (point 16).

## Decision

We will found an endpoint from each MAC address the entries name that no device holds, known by a
learned MAC address.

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
   - that endpoint is known by weak identifiers alone.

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

**Out of scope:**

- the links of an endpoint and its moves, which their own ADRs decide;
- a device that queries a resolved address, which G-2 does not ask for;
- private MAC addresses that a phone or laptop changes. Each is an endpoint of its own;
- an endpoint that a device later shows to be itself by a strong or medium identifier, where
  clause 8 does not join them. The two stay apart, and the operator merges them by hand (G-13);
- how a correction by hand names an endpoint, which clause 18 of
  API-devices-merge-by-identifier-strength already decides.

## Latitude

- The field name and the shape of the resolved addresses on a device, in the core and in the
  REST list. They need no ADR.

## Alternatives considered

- **The kind `mac`, medium** — a MAC address that a switch learned would then merge two devices
  alone, against point 1 and G-5.
- **An entity of its own beside the devices** — point 1 rejects it. It also gives a security team
  two lists to correlate, the problem the specification names.
- **A placeholder of the topology** — a placeholder names an end of a link, not an inventory. An
  endpoint seen only in a resolution table would then not exist.
- **An endpoint beside the device that holds the MAC address** (question 9 b) — one device shown
  twice.
- **Recognition of a queried endpoint by its resolved address** (question 8 b) — a stale resolution
  entry would hand an endpoint's history to whichever device took its address.
- **The resolved addresses among the addresses a device holds** — clause 9 of
  API-devices-merge-by-identifier-strength would then recognize a device by an address that a
  router claims, which overstates (Q-3).
- **A superseding ADR of API-devices-merge-by-identifier-strength** (question 15 b) — it would move
  every citation of 22 clauses that do not change.

## Sources / Prior art

- RFC 7042, section 2.1, <https://www.rfc-editor.org/rfc/rfc7042.txt>: the Group bit is the bit
  01 of the initial octet of a MAC address. Its section 2.1.2 gives the documentation range of MAC
  addresses the tests use.
- RFC 5798 (VRRP) and RFC 2281 (HSRP), for the virtual MAC addresses that the core already reads
  as naming no device.
- API-devices-merge-by-identifier-strength, its clauses 1, 8, 9, 12, 14, and 22, and the
  maintainer's reading of G-5 under its clause 22.

## Consequences

- Positive: a security team finds every MAC address in the network in the one list of devices,
  with its addresses and its evidence.
- Positive: an endpoint that is later queried keeps its identifier and its history.
- Negative: a network of private MAC addresses gives many endpoints that are one device each day.
- Negative: an endpoint that a queried device turns out to be by a serial number stays a second
  device until a merge by hand.
- Negative: two queried devices that list one MAC address, such as a clone, a bond, or a pair of
  high availability, continue the endpoint once. The second stays a device of its own (clause 8).
- Negative: an endpoint is a device, and pruning deletes no device (API-derive-per-wave §8). Its MAC
  address stays listed after the endpoint left every table. Its resolved addresses go with their
  entries. The resolution list of a router that is silent or no longer asked stays in force, so
  the addresses it resolves stay listed until it answers again. The extended constraint bounds its
  locations and moves, not the endpoint.
  - The maintainer accepted this on 2026-12-27 as a named limit of the spec (points 22 and 25).
  - Removing a device needs a decision of its own before the system runs in a network of
    personal devices. The backlog holds it.
- Follow-ups: the glossary's entry *Endpoint* widens to a device known by its learned MAC address,
  also one never seen at a switch port; whether discovery queries resolved addresses; the removal
  of a device no longer seen; the merge of an endpoint into a device that holds its MAC address
  once it is queried.

## Enforcement

The tests of `crates/mod-inventory/tests/endpoints.rs` cite this ADR with
`Verifies: API-endpoints-by-learned-mac`:

- `a_learned_mac_address_no_device_holds_founds_an_endpoint` (clauses 1, 4, 7);
- `the_same_learned_mac_address_in_a_later_run_stays_one_endpoint` (clause 6);
- `a_group_or_virtual_router_mac_address_founds_no_endpoint` (clause 2);
- `only_learned_forwarding_entries_and_dynamic_or_static_resolution_entries_count` (clause 3);
- `a_mac_address_a_device_holds_as_its_own_founds_no_endpoint` (clause 5);
- `a_mac_address_two_devices_hold_as_their_own_names_neither` (clause 5);
- `an_endpoint_that_answers_with_its_mac_address_keeps_its_identifier` (clause 8);
- `an_endpoint_split_by_hand_from_a_device_stays_apart` (clause 8);
- `a_second_device_that_lists_a_continued_endpoints_mac_address_stays_apart` (clause 8);
- `a_device_lists_the_addresses_resolved_to_its_mac_address_apart_from_its_own` (clause 9);
- `a_resolved_address_recognizes_no_device` (clause 9);
- `a_resolved_address_goes_with_its_entry` (clause 9);
- `a_queried_device_lists_the_addresses_resolved_to_its_interfaces_mac_address` (clause 9);
- `an_endpoint_whose_mac_address_a_device_holds_as_its_own_lists_no_resolved_address` (clause 9);
- `the_endpoints_of_the_same_entries_get_the_same_identifiers` (clause 7, with clause 13 of
  API-devices-merge-by-identifier-strength).

A test of `core-model` cites this ADR. It holds the lookup of clause 5 and the rule of clause 2.

The test `a_resolution_entry_makes_no_link` of `crates/mod-topology/tests/forwarding.rs` cites this
ADR (clause 10).

**Not mechanically decidable:** that the inventory reads the entries through the function that
selects the lists in force (clause 3). A copy may look like anything. Review reads the module, as
API-lists-in-force-by-order asks.
