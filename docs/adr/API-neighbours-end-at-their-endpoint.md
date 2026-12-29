# API-neighbours-end-at-their-endpoint: The inventory merges sightings into devices by the strength of their identifiers, each device keeps the identifier it got when first seen, and a report whose chassis ID is the learned MAC address of one endpoint ends at that endpoint

- **Status:** 🟡 proposed
- **Date:** 2026-12-29
- **Deciders:** Markus Brigl (maintainer)
- **Applies to:** `crates/mod-inventory/`, `DeviceId`, `Device`, `Alias`, and `Merge` of `crates/core-model/`, the rating of identifiers in `crates/core-model/src/kinds.rs`, `schema/scout/inventory/correction/v1/`, the device filter by an identifier or an alias in the Repository port of `crates/core-app/` and its contract tests, the functions of `crates/core-model/` that decide what names no device and what a device's own list leaves out, their readers in `crates/mod-topology/` and `crates/mod-discovery/`, the placeholders of `crates/mod-topology/` and `Placeholder` of `crates/core-model/`, and the lookup of a neighbour's device in `crates/mod-topology/`
- **Supersedes:** [API-devices-merge-by-identifier-strength](API-devices-merge-by-identifier-strength.md)

## Context

API-devices-merge-by-identifier-strength decided the identity of a device and how a report finds
its placeholder. This ADR takes over its clauses 1 to 21 word for word, under the same numbers. It
changes the first sentence of clause 22 alone, and adds clause 23: a report whose chassis ID is the
`learned-mac` of exactly one endpoint ends its link at that endpoint, and founds no placeholder.

**One device shown twice.** A switch reports a neighbour by LLDP at one of its ports, by the
neighbour's chassis MAC address. Its forwarding table holds that MAC address as learned at the
same port. No run queries the neighbour. The inventory founds an endpoint of that MAC address,
known by its `learned-mac` (clause 7 of API-endpoints-joined-by-one-device). The topology ends
the one-sided link of the report at a placeholder of its `chassis-id`, by clause 22 of
API-devices-merge-by-identifier-strength. So one device shows twice:

- as an endpoint without a link, since the port is an uplink by clause 4 of
  ARC-forwarding-links-only-beyond-doubt;
- as the placeholder at the end of the report's link.

A report finds a device by the identifiers that device holds, through the lookup of `core-model`
that `far` of `crates/mod-topology/src/lib.rs` calls. The endpoint holds the MAC address as a
`learned-mac`, not as a `chassis-id`, so the lookup does not find it, and the report counts as a
report of a neighbour that no device holds. Ticket 11 of the feature spec
endpoints-from-mac-and-arp-tables found it in the recordings of the Zyxel switch. These pins
show it:

- `recorded_zyxel_forwarding_table_gives_its_endpoints` of
  `crates/mod-inventory/tests/endpoints.rs` and of `crates/mod-topology/tests/forwarding.rs`;
- `r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link` of
  `crates/mod-topology/tests/links.rs`.

`docs/ARCHITECTURE.md` names it among the known limits of `mod-inventory`.

The design revision of 2026-12-29 left two readings open. The maintainer took the first on
2026-12-29: the report's link ends at the endpoint, and the report founds no placeholder. The
second, that the two stay apart, stands under *Alternatives considered*.

The forces of this change:

- **Q-3**: never overstate. One device shown as two overstates the inventory and the topology.
- **G-5**: weak identifiers alone never merge two devices. The `learned-mac` is weak (clause 1 of
  API-endpoints-joined-by-one-device). The topology finds the endpoint by it and merges no two
  devices, as clause 22 finds a placeholder by a weak identifier.
- The forwarding entries already find an endpoint so. Clause 2 of
  ARC-forwarding-links-only-beyond-doubt finds the device an entry's MAC address names, else the
  endpoint that holds it as its `learned-mac`.
- The topology reads the devices the inventory derived, in the same unit of work
  (ARC-topology-derives-after-the-inventory). The endpoint thus gains no identifier of the report.
- An endpoint has no interfaces. The report's port of the neighbour resolves to no interface of
  it, as it resolves to none of a placeholder.
- The links of an endpoint stand outside the scope of API-endpoints-joined-by-one-device. That
  ADR thus keeps its clauses.

**The decision this ADR carries over.** The context of API-devices-merge-by-identifier-strength
follows as it stands. In it, "this ADR" is API-devices-merge-by-identifier-strength, and its
clauses are those this ADR carries under the same numbers.

A device's identifier is what every client of the API names: a query of devices filters by it,
a link ends at it, and a correction by hand names a device by it
([ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md), clause 4). Which
sightings form one device decides what the inventory overstates or misses (Q-3).

The rules stood in the bullet *Device identity* of the section *Implementation decisions* of the
feature spec snmp-discovery, `docs/plan/snmp-discovery/spec.md` at 5fcdd0d. The maintainer
decided the identifier rules there on 2026-12-22. The design revision of 2026-12-25 closed the
spec and deleted it. No decision in force holds the rules since:

- G-5 states only their core: the same strong identifier is one device, weak identifiers alone
  never merge two devices, and every merge names its evidence and can be undone.
- [ARC-derivers-read-their-earlier-results](ARC-derivers-read-their-earlier-results.md), now
  superseded by [API-derive-per-wave](API-derive-per-wave.md), left out "the rules by which
  `mod-inventory` keeps an identifier, records an alias, and gives a new one, which the feature
  spec and its ticket decide". Its successor does not state them either.
  [API-derive-per-wave](API-derive-per-wave.md) leaves how a module derives a new identifier out
  of its scope, with no ADR, as long as its clause 14 holds. It words that rule as the spec did,
  "from the first observation that founded a device". Clause 12 below records the rule and keeps
  that clause 14.
- `docs/ARCHITECTURE.md` describes them in the entry of `mod-inventory`, below the ADRs.

This ADR records the rules as the spec decided them and as the tests of
`crates/mod-inventory/tests/identity.rs` hold them on `main` at 78da8a3. Clauses 1 to 20 decide
nothing new.

Clause 21 is new. A neighbour may announce an address that names no single device: the
unspecified address, its IPv4-mapped form, or a link-local address, as a management address or
as a chassis ID. The topology took it for an identifier, so two neighbours met as one
placeholder, and a run counted two reports as one device. A device listed the unspecified or a
loopback address among its own where a database written before the adapter left them out still
holds it. The maintainer decided on 2026-12-25 that the rule stands in this ADR, beside clause 2,
and not in an ADR of its own.

Clause 22 is new too, the placeholder counterpart of clause 8. It states the rule of the feature
spec neighbours-meet-their-device, `docs/plan/neighbours-meet-their-device/spec.md` at a427729,
under *Implementation decisions*. The topology named a placeholder by the strongest identifier of
each report, and joined every report that gave the same one. So two neighbours that no device holds
and that announce one address, such as a shared virtual address, met as one placeholder, also
where their names differed. Conversely, one neighbour reported by LLDP with its chassis ID and by
CDP without one was two placeholders, and its reporter's port was marked shared. The maintainer
answered the questions of the clause on 2026-12-26, before it was drafted: a report whose
identifiers name several placeholders joins the one founded first that it does not contradict,
and the reports of a placeholder whose every identifier is taken join an earlier one. The
maintainer read G-5 so that a placeholder found by a weak identifier is no merge of two devices.

### Differences between the code and the spec

The revision found two places where the code, the tests, and the overview say more than the
spec, or other than it. The *Decision* below words both as the code does. The maintainer
answered both on 2026-12-25: the code's rules stand as clauses 9, 10, and 12 state them.
*Alternatives considered* names the spec's wording of each as rejected, with the reasons:

1. **The recognition of a device without other identifiers.**
   - The spec: "A device without other identifiers is recognized by the same IP address, scope,
     and sysObjectID."
   - The code (`holder_for` in `crates/mod-inventory/src/identity.rs`): a sighting is recognized
     as the device that holds an address it was asked at in the scope now. Either the sighting or
     that device must be known by weak identifiers alone. Their sysObjectIDs must agree, or one
     must be unknown.
   - Failing that, the code recognizes a sighting with weak identifiers alone as the device
     founded last of those known by weak identifiers alone that were asked at the address.
   - So the code also recognizes a sighting whose sysObjectID is unknown, such as a reachability
     answer alone. It lets a strong or medium identifier claim a device known by its address
     alone, which the spec states only as "a device keeps its identifier when it gains a stronger
     identifier".
2. **The identifier of a new device.**
   - The spec: "A new device takes an identifier from the observations that founded it, without
     randomness."
   - The code (`anchor` in `crates/mod-inventory/src/output.rs`): the scope and the best strong or
     medium identifier of the device, by the time it is first derived. A device known by weak
     identifiers alone takes the first address of its first sighting, the one that sorts first as
     text, or else the first identifier of its subject, and its sysObjectID where known.
   - So a device founded by its address whose later sighting in the same derivation brings a
     serial number is named by the serial number, not by the founding address. A device known by
     its address and named so in an earlier derivation keeps that name (clause 14).

The spec does not speak of a sighting that shares identifiers with several devices, two of which
contradict each other. Clause 7 words it as `place` in `crates/mod-inventory/src/identity.rs`
does it. The sighting joins the device that holds an address it was asked at, or else the device
founded first, and the other devices merge into that one or stay apart. So a medium identifier
of a device at the address wins over a strong identifier of a device elsewhere. The maintainer
answered the case on 2026-12-25: the code's rule stands as clause 7 states it. *Alternatives
considered* names the preference for the strongest shared identifier as rejected, with the
reason.

Two further limits the maintainer accepted on 2026-12-22 stand as known limits in the entry of
`mod-inventory` in `docs/ARCHITECTURE.md`, not as differences:

- which of two devices with the same fixed identifiers a sighting at a new address continues;
- that undoing a merge whose side had no identifier of its own takes two corrections, and that a
  merge by hand that names devices records no sides.

## Decision

We will merge sightings by identifier strength, keep each device's first identifier, and end a
report at its endpoint by its chassis ID.

**The identifiers.**

1. The inventory must rate each identifier by its kind:
   - strong: an SNMP engine ID, and a serial number of a chassis with its vendor;
   - medium: an LLDP chassis ID, and a base MAC address;
   - weak: an address in a scope, a name, and every other kind.
2. A virtual MAC address of VRRP or HSRP must count as no identifier, as a MAC address and as a
   chassis ID.
3. Two sets of identifiers contradict where both hold values of one strong kind and share none of
   them.

**The merge by the rules.**

4. The inventory must assign sightings to devices in the order they were seen.
5. A sighting that shares a strong identifier with a device must join that device, unless the two
   contradict or clause 7 keeps the device apart.
6. A sighting that shares a medium identifier with a device must join that device, unless the two
   contradict or clause 7 keeps the device apart.
7. Where a sighting and a device share a strong or medium identifier and contradict, the sighting
   must not join the device.
   - The device the sighting joins or founds must name a conflict.
   - The device the sighting contradicts must name a conflict too.
   - Each conflict must name the shared identifier, the other device, and the evidence of both.

   Clauses 5 and 6 may join a sighting to several devices. The sighting must then join one of
   them, and each other one must merge into it or stay apart:
   - The inventory must take those devices in this order: first the devices that hold an address
     the sighting was asked at now, then the rest. It must take each part by the time the
     inventory founded the device. A device that took in another device counts by its own
     founding.
   - The sighting must join the first device of that order.
   - Each further device must merge into the first device, in that order, unless one of these
     holds between the two as they stand then:
     - the two contradict;
     - a split by hand keeps the two apart;
     - the two hold the same strong and medium identifiers, and neither holds an address now.
   - A further device that contradicts the first device must stay apart, and each of the two
     must name a conflict.
   - A further device that a split by hand or the same identifiers keep apart must stay apart
     without a conflict.
8. Weak identifiers alone must never merge two devices.
   - An address that a device only lists, and was not asked at, must recognize no device.

**The recognition by address.**

9. A sighting that clauses 5 and 6 join to no device must be recognized by an address it was
   asked at in the scope. It must be recognized as the device that holds that address now, where
   all of these hold:
   - the sighting or that device is known by weak identifiers alone;
   - their sysObjectIDs agree, or one of them is unknown;
   - no split by hand keeps the two apart.
10. Failing clause 9, a sighting with weak identifiers alone must be recognized as the device
    founded last of a set. The set holds the devices known by weak identifiers alone that were
    asked at an address the sighting was asked at.
    - The conditions on the sysObjectIDs and on a split by hand of clause 9 hold here too.
11. A sighting that no clause joins to a device must found a new device.

**The identifier of a device.**

12. A new device must take its identifier from these, in this order:
    - its scope and its best strong or medium identifier, an engine ID first, then a serial
      number, a chassis ID, and a MAC address;
    - known by weak identifiers alone, its scope and the first address of its first sighting;
    - known by weak identifiers alone, with a first sighting asked at no address, its scope and
      the first identifier of its subject.

    The first address is the one that sorts first as text. The first identifier of a subject is
    the one that sorts first, by its kind and then by its value. A device known by weak
    identifiers alone must also take its sysObjectID where known.
13. Nothing random may enter an identifier.
    - The same observations derived from no earlier results must give the same identifiers.
    - An identifier handed out before must be told apart by `~2`, `~3`, and so on.
14. A device must keep its identifier when it gains a stronger identifier, a unit, or an address.
    - A device continues each identifier and alias of the earlier devices whose evidence it
      shares.
    - A device must keep its identifier after the observations it was founded on are pruned.

**The merge and the split.**

15. A merge must keep the identifier of the device seen first, by the time each was first seen.
    - The identifier of the other device must become an alias, with the evidence it came with.
    - Each merge must name its evidence.
    - A merge by the rules must name the two sides a split by hand undoes it by.
    - A merge by hand must name the identifiers of the two sides of its correction. Where the
      correction names devices alone, the merge names no sides.
16. A query of devices by an identifier must find the device that holds it as its own or as an
    alias.
17. A split by hand must keep the identifier on the side seen first.
    - Each alias must go back to the side whose evidence it came with.
    - A side without an alias of its own must get a new identifier by clause 12.

**The correction by hand.**

18. A correction by hand must name each side by identifiers, or by devices by their identifiers
    or aliases.
19. A correction by hand must win over the rules.
    - A split by hand must keep its two sides apart in every later derivation.
    - A merge by hand must join every device that holds an identifier or a device of either side,
      also where their strong identifiers contradict.
20. A side named by a device must outlast the device's move to another address.

**What names no device.**

21. An address that names no device must count as no identifier of a neighbour, beside the
    virtual MAC address of clause 2. It must count as no address of a report in a run either.
    - `core-model` must decide in one place what names no device and what a device's own list
      leaves out.
    - `core-model` must read an address in its canonical form, so an IPv4-mapped address
      counts as its IPv4 address.
    - `core-model` must read an IPv6 address without its zone.
    - The unspecified address and a link-local address name no device, in IPv4 and in IPv6.
    - `mod-topology` must drop a chassis ID and each management address that name no device from
      the identifiers of a neighbour. It must drop them before the lookup and before a placeholder.
    - A neighbour left with no identifier must give no link and no placeholder.
    - `mod-discovery` must drop each address that names no device from the addresses of a report,
      so that the address joins no two reports.
    - `mod-topology` and `mod-discovery` must read a management address in its canonical form.
    - A loopback address must stay an identifier of a neighbour.
    - `mod-inventory` must leave the unspecified and loopback addresses out of the addresses a
      device lists, their IPv4-mapped forms included.
    - `mod-inventory` must list each other address in the form the device lists it. A device thus
      keeps a link-local address it lists.
    - A device must keep each address it was asked at, among its addresses and as its
      identifier.
    - The SNMP adapter may keep its filters of what a reporter leaves out.

**How a report finds its placeholder.**

22. A report of a neighbour that no device holds, and that clause 23 ends at no endpoint, must find
    its placeholder by an identifier.
    That identifier is its strongest one that names exactly one placeholder, unless the report
    and that placeholder contradict. The report finds none so where several of its identifiers
    of that identifier's strength each name exactly one placeholder, and not the same one.
    - In this clause, a report and a placeholder contradict where both hold values of one strong
      or medium kind and share none of them.
    - A report and a placeholder that share a chassis ID do not contradict, whatever their names.
    - Where no such kind decides, they contradict where both hold names reported by one protocol
      and share none of the names that protocol reported.
    - `mod-topology` must not read names of two protocols as a contradiction.
    - A name must name each placeholder that holds it, whichever protocol reported it.
    - A report that finds no placeholder so, and whose identifiers name several placeholders,
      joins the one founded first of those it does not contradict.
    - A report that contradicts each placeholder its identifiers name must found one.
    - A report whose identifiers name no placeholder must found one.
    - A report of a neighbour that clause 21 leaves with no identifier must found no placeholder.
    - A placeholder's identifier must be the kind and the value of one of its identifiers.
    - `mod-topology` must write it once all reports are read, to the placeholders in the order
      they were founded.
    - Each placeholder must take the first of its identifiers that no earlier placeholder took.
      The order is a chassis ID, then an address, then a name. Within one kind, the value that
      sorts first as text comes first.
    - A placeholder each of whose identifiers an earlier placeholder took must not stay. Its
      reports must join the placeholder founded first that holds its first identifier of that
      order.
    - `mod-topology` must not add a suffix to a placeholder's identifier.
    - A placeholder found by a weak identifier is a lookup, not a merge of two devices. So clause
      8 does not forbid it, by the maintainer's reading of G-5 on 2026-12-26. Nor does it forbid
      the join of a placeholder that must not stay.

**How a report finds an endpoint.**

23. A report of a neighbour that no device holds must end its link at the endpoint that holds the
    report's chassis ID as its `learned-mac`.
    - It must do so only where all of these hold:
      - exactly one device holds that `learned-mac`;
      - that device is known by weak identifiers alone;
      - no sighting of a query has joined that device, by a clause or by hand.
    - Such a report must found no placeholder.
    - An endpoint found by its `learned-mac` is a lookup, not a merge of two devices. Clause 22
      reads a placeholder found by a weak identifier so.

**Out of scope:**

- which of two devices with the same fixed identifiers a sighting at a new address continues. The
  inventory gives it to the device founded first today, and a later decision may change that (a
  known limit in the entry of `mod-inventory` in `docs/ARCHITECTURE.md`);
- a single correction that undoes a merge whose side had no identifier of its own (the second
  known limit there);
- how the inventory reads observations into sightings, and the lists in force of a device, which
  [API-subject-data-ends-after-absence](API-subject-data-ends-after-absence.md) decides;
- when and from what the inventory derives, which
  [API-subject-data-ends-after-absence](API-subject-data-ends-after-absence.md) decides;
- how a link names its ends, which
  [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md) decides;
- how two corrections by hand stand to each other. The schema `inventory.correction/1` states
  that the latest correction of a subject counts. The code applies a merge by hand under another
  subject after every split, and checks it against none;
- a report of the same neighbour that names no chassis ID, such as one by CDP. Clause 22 finds or
  founds its placeholder, beside the endpoint that clause 23 finds for the report by LLDP;
- a report whose chassis ID is the `learned-mac` of no endpoint, and whose management address an
  endpoint lists by clause 9 of API-endpoints-joined-by-one-device.

## Latitude

None.

## Alternatives considered

- **Keep the endpoint and the placeholder apart, and record why they are no double.** The second
  reading of the design revision of 2026-12-29. The maintainer rejected it on 2026-12-29, and took
  clause 23.
  - One neighbour would stay two devices in every list a client reads, against Q-3.
  - The forwarding entries already end at the endpoint by its `learned-mac`
    (ARC-forwarding-links-only-beyond-doubt, clause 2). A neighbour report that does not would
    read the same MAC address in two ways.
- **Let the inventory join the endpoint and the neighbour report.** The inventory would read the
  neighbour reports, and the endpoint would hold the chassis ID too.
  - The inventory reads no neighbour report. The topology reads the devices of the inventory,
    not the other way round (ARC-topology-derives-after-the-inventory).
  - The endpoint would gain a medium identifier from another device's claim. Clause 6 would then
    merge a later sighting into it by that claim, which G-5 and Q-3 forbid.
- **End the report at the endpoint before the lookup of its other identifiers.** A report whose
  address or name a device holds would then end at the endpoint of its chassis ID instead. That
  changes which device a report ends at where a device holds it, beyond the case the maintainer
  decided.
- **Leave the rules in `docs/ARCHITECTURE.md` alone.** The overview describes the system below
  the ADRs and changes with it. A rule every client of the API relies on would then change in a
  refactoring without a decision.
- **Word the recognition by address as the spec did: the same IP address, scope, and
  sysObjectID.** The maintainer rejected both forms of it on 2026-12-25, and kept clauses 9
  and 10.
  - Require the same sysObjectID, so that a sighting or a device with none is never recognized by
    its address. This would split a reachability answer from the answer of the same address that
    follows it in the same run
    (`an_address_that_answered_becomes_the_device_queried_there`). It would also take the
    identifier from a device known by its address that answers with a serial number
    (`a_device_known_by_its_address_keeps_its_identifier_when_it_answers_with_a_serial_number`).
  - Drop the fallback of clause 10, so that a weak sighting that a split by hand keeps from the
    holder founds a new device each run. An undone claim would then grow a new device every run
    (`an_undone_claim_stays_two_devices_run_after_run`).
- **Word the identifier of a new device as the spec did: from the observations that founded
  it.** The identifier would come from the founding sighting alone, so that a device founded by
  its address and joined by a serial number in the same derivation is named by its address. The
  maintainer rejected it on 2026-12-25, and kept clause 12.
  - Clause 14 keeps an identifier once a derivation handed it out. So clause 12 changes a name
    only in a derivation that names the device for the first time.
  - A reachability answer and the answer of the query are two sightings of one derivation. This
    form would name such a device by its address, which moves on to other devices, for no gain a
    test shows.
- **Join a sighting that shares identifiers with several devices to the device that shares the
  strongest identifier with it, and take the address only between equals.** The maintainer
  rejected it on 2026-12-25, and kept clause 7.
  - The address the sighting was asked at is the evidence that the device at that address is the
    one answering there now.
  - This form would move a device's sighting to another device by an engine ID that the
    contradiction already shows to be shared by two devices.
  - Either way both devices name a conflict, so neither form hides the case.
- **Fold the rules into a successor of
  [API-derive-per-wave](API-derive-per-wave.md).** That ADR decides when the core derives and
  what a module reads. The identity rules are one module's, and would make its successor two
  decisions.
- **Found a placeholder of its own for a report whose identifiers name several placeholders, and
  none exactly one that it does not contradict.** The maintainer rejected it on 2026-12-26, and
  kept the join of clause 22 to the placeholder founded first.
  - Where an earlier placeholder holds each identifier of such a report, its own placeholder
    would take no identifier of its own, and would not stay.
  - The join follows clause 7, where a sighting joins the first device of its order.
- **Give a suffix to a placeholder each of whose identifiers an earlier placeholder took.** The
  maintainer rejected it on 2026-12-26, and kept the join of clause 22 to the placeholder founded
  first that holds its first identifier.
  - A suffix breaks clause 4 of
    [ARC-hand-set-links-are-corrections](ARC-hand-set-links-are-corrections.md), by which a
    placeholder's identifier names an identifier that a device may hold.
  - Every report of such a placeholder joins an earlier placeholder today, so the join keeps
    what a reader of the topology sees.
- **Random or sequential identifiers.** A random one breaks clause 13. A sequence depends on the
  order of the earlier results and on which ones were pruned. Both lose the reading of an
  identifier as what founded the device.

## Sources / Prior art

- The ticket `docs/plan/revision-2026-12-29/07-a-neighbour-that-is-not-queried-is-one-device.md`,
  and the backlog entry it was made from, deleted in its commit.
- The code at 70ea64b: `far` and `neighbour_ids` of `crates/mod-topology/src/lib.rs`, and
  `Lookup` of `crates/core-model/src/device.rs`.
- The pins named under *Context*, on the recordings of the Zyxel switch.
- No external source: the decision applies the project's own rules to one more case.

The sources of API-devices-merge-by-identifier-strength stand:

- The bullet *Device identity* of `docs/plan/snmp-discovery/spec.md` at 5fcdd0d, and G-5, G-13,
  and Q-3 of the specification.
- The code at 78da8a3: `crates/mod-inventory/src/identity.rs`, `names.rs`, `output.rs`, and
  `sighting.rs`, and `strength` in `crates/core-model/src/kinds.rs`.
- The virtual MAC addresses of clause 2, as `is_virtual_router_mac` checks them, each read again
  on 2026-12-25. The function stood in `crates/mod-inventory/src/sighting.rs` then and stands in
  `crates/core-model/src/kinds.rs` now. Its comment cites the two RFCs as below. For HSRP
  version 2 it names Cisco's *Configuring HSRP* and *HSRP for IPv6*; the chapters of the guide
  below state the same ranges.
  - RFC 5798, section 7.3: `00-00-5E-00-01-{VRID}` for VRRP over IPv4 and `00-00-5E-00-02-{VRID}`
    over IPv6 (<https://www.rfc-editor.org/rfc/rfc5798>);
  - RFC 2281, section 6.1: `0000.0C07.ACXX` for HSRP version 1
    (<https://www.rfc-editor.org/rfc/rfc2281>);
  - Cisco, *First Hop Redundancy Protocols Configuration Guide*, chapter *HSRP Version 2*:
    `0000.0C9F.F000` to `0000.0C9F.FFFF`
    (<https://www.cisco.com/c/en/us/td/docs/ios-xml/ios/ipapp_fhrp/configuration/xe-16/fhp-xe-16-book/fhp-hsrp-v2.html>);
  - the same guide, chapter *HSRP for IPv6*: `0005.73A0.0000` to `0005.73A0.0FFF`
    (<https://www.cisco.com/c/en/us/td/docs/ios-xml/ios/ipapp_fhrp/configuration/xe-16/fhp-xe-16-book/ip6-fhrp-hsrp-xe.html>).

## Consequences

- Positive: a rule that the identifier of every device rests on stands in a decision, and a
  change of it needs a superseding ADR.
- Positive: the two differences from the spec and the case it is silent on become explicit, and
  the maintainer decided them.
- Negative / trade-offs: the record is long. Clauses 9, 10, and 12 carry branches that the spec
  did not have, which a reader has to follow to know a device's name.
- Negative / trade-offs: clause 21 binds `mod-topology` and `mod-discovery`, which the title does
  not name. A neighbour known only by an address that names no device gives no link and no
  placeholder, so its report shows nowhere in the topology.
- Negative / trade-offs: clause 22 renames placeholders, since an id follows the order the
  placeholders were founded in and the order of clause 22.
  - A neighbour reported by CDP alone and by LLDP with its chassis ID is listed as the
    placeholder of its chassis ID, no longer of its address.
  - Two neighbours at one address swap their ids where a later run stores their reports in the
    other order. So a later run may rename both.
  - A neighbour without a chassis ID that announces several addresses is named by the address
    that sorts first as text, no longer by the one reported first. `198.51.100.10` sorts before
    `198.51.100.9`.
  - A link set by hand whose end names a placeholder by an identifier other than its id stays as
    named (ARC-hand-set-links-are-corrections, clause 4).
- Negative / trade-offs: a report whose address names two placeholders joins the one founded
  first. So of two reports that announce the same single address, the later one may join
  another placeholder than the one the earlier report founded.
- Positive: a neighbour that no run queries, whose MAC address a switch learned, shows once, as
  the endpoint at the end of the report's link (Q-3).
- Negative / trade-offs: the end of such a link changes from the placeholder of the chassis ID to
  the endpoint's identifier. A client that kept the placeholder's identifier finds it no longer.
- Negative / trade-offs: a link set by hand whose end names the placeholder of such a chassis ID
  stays as named. The endpoint holds the MAC address as its `learned-mac`, not as a chassis ID
  (ARC-hand-set-links-are-corrections, clause 4).
- Negative / trade-offs: the same neighbour reported by a protocol without its chassis ID still
  founds a placeholder by clause 22, beside the endpoint.
- Negative / trade-offs: the supersession moves every `Verifies:` marker of
  API-devices-merge-by-identifier-strength to this ADR. The clauses keep their numbers, so each
  cited clause keeps its number too.
- Follow-ups: the lookup of a neighbour in `mod-topology` follows clause 23. The pins on the
  recordings of the Zyxel switch, and the known limit of `mod-inventory` in
  `docs/ARCHITECTURE.md`, then state what the recordings give.
- Positive: each test named under *Enforcement* cites this ADR with a `Verifies:` marker, so the
  traceability check passes once the ADR is accepted.

## Enforcement

The tests of `crates/mod-inventory/tests/identity.rs` hold clauses 1 to 20, by name. Clause 21
is held by tests of `crates/mod-topology/tests/links.rs`, `crates/mod-discovery/tests/targets.rs`,
and `identity.rs`, by name. Clauses 22 and 23 are held by tests of `links.rs`, by name. Each test
named here cites this ADR with `Verifies: API-neighbours-end-at-their-endpoint`:

- Clause 1: `i7_one_engine_id_at_two_addresses_is_one_device`,
  `i1_a_serial_number_at_a_new_address_is_one_device_with_both_addresses`,
  `a_shared_base_mac_merges`, `a_shared_chassis_id_merges`,
  `a_weak_identifier_alone_merges_no_two_devices`.
- Clause 2: `i5_devices_sharing_a_virtual_router_mac_are_not_merged`,
  `a_virtual_router_mac_as_a_chassis_id_merges_no_two_devices`.
- Clause 3: `i3_one_engine_id_with_two_serial_numbers_is_two_devices_and_a_conflict_naming_both`.
- Clause 4:
  `i2_another_serial_number_at_the_same_address_is_a_new_device_that_takes_the_address`.
- Clause 5: `i1_a_serial_number_at_a_new_address_is_one_device_with_both_addresses`,
  `i7_one_engine_id_at_two_addresses_is_one_device`,
  `r1_a_device_without_components_is_known_by_its_engine_id`,
  `i4_a_stack_of_three_units_is_one_device_with_three_serial_numbers`.
- Clause 6: `a_shared_base_mac_merges`, `a_shared_chassis_id_merges`,
  `undoing_a_merge_of_two_devices_a_sighting_bridges_restores_both_devices`,
  `a_shared_base_mac_against_two_serial_numbers_is_two_devices_and_a_conflict_on_each`.
- Clause 7: `i3_one_engine_id_with_two_serial_numbers_is_two_devices_and_a_conflict_naming_both`,
  `a_shared_base_mac_against_two_serial_numbers_is_two_devices_and_a_conflict_on_each`.
  Of a sighting that clauses 5 and 6 join to several devices:
  - the device at the address first, and the split by hand:
    `an_undone_merge_of_one_serial_at_two_addresses_lasts_when_a_device_moves`;
  - the device founded first, and the merge of each further device:
    `undoing_a_merge_of_two_devices_a_sighting_bridges_restores_both_devices`;
  - the same identifiers and no address:
    `two_devices_no_split_tells_apart_are_not_joined_without_a_merge`;
  - a further device that contradicts the first device, and the conflict on each:
    `a_sighting_that_bridges_two_contradicting_devices_joins_the_first_and_both_name_a_conflict`.
- Clause 8: `a_weak_identifier_alone_merges_no_two_devices`,
  `an_address_a_device_lists_recognizes_no_device`,
  `a_module_moved_between_two_devices_does_not_merge_them`.
- Clause 9:
  `a_device_with_only_an_address_is_recognized_by_address_scope_and_object_identifier`,
  `an_address_that_answered_becomes_the_device_queried_there`,
  `a_device_known_by_its_address_keeps_its_identifier_when_it_answers_with_a_serial_number`,
  `a_later_answer_without_components_stays_with_the_device_at_its_address`,
  `an_identified_sighting_claims_no_device_that_lost_its_address`,
  `undoing_the_recognition_of_a_weak_sighting_restores_both_devices`,
  `a_contradicting_sighting_is_recognized_as_the_device_known_by_its_address_alone`,
  `an_object_identifier_with_one_leading_dot_agrees_with_it_without`.
- Clause 10: `undoing_the_claim_of_an_address_that_answered_restores_both_devices`,
  `an_undone_claim_stays_two_devices_run_after_run`,
  `a_weak_sighting_at_two_addresses_joins_the_device_founded_last_of_both`,
  `a_weak_sighting_at_two_addresses_joins_the_later_device_at_the_first_address`,
  `a_weak_sighting_at_two_addresses_skips_the_later_device_whose_object_disagrees`.
- Clause 11:
  `i2_another_serial_number_at_the_same_address_is_a_new_device_that_takes_the_address`,
  `a_weak_identifier_alone_merges_no_two_devices`.
- Clause 12: `a_device_known_by_weak_identifiers_alone_is_named_by_the_address_asked`,
  `a_device_with_only_an_address_is_recognized_by_address_scope_and_object_identifier`,
  `an_address_that_answered_becomes_the_device_queried_there`,
  `i1_a_serial_number_at_a_new_address_is_one_device_with_both_addresses`,
  `a_device_asked_at_no_address_is_named_by_the_first_identifier_of_its_subject`,
  `a_device_first_seen_with_a_leading_dot_is_named_by_the_object_identifier_without_it`.
- Clause 13: `the_same_observations_derived_twice_from_no_results_give_the_same_identifiers`,
  `undoing_a_merge_of_two_devices_a_sighting_bridges_restores_both_devices`.
- Clause 14:
  `a_device_known_by_its_address_keeps_its_identifier_when_it_answers_with_a_serial_number`,
  `a_stack_keeps_its_identifier_when_a_unit_with_a_smaller_serial_number_joins_it`,
  `a_merged_device_split_by_hand_keeps_its_identifier_on_one_side_and_both_stay_apart`,
  `a_device_keeps_its_identifier_after_the_observations_it_was_founded_on_are_pruned`,
  `a_device_seen_first_keeps_its_identifier_once_its_first_sighting_is_pruned`.
- Clause 15:
  `two_devices_merged_keep_the_identifier_of_the_one_seen_first_and_the_other_as_an_alias`,
  `a_merge_after_a_split_keeps_the_identifier_of_the_device_seen_first`,
  `every_merge_lists_its_evidence_and_undoing_it_restores_both_devices`.
- Clause 16:
  `two_devices_merged_keep_the_identifier_of_the_one_seen_first_and_the_other_as_an_alias`
  gives the alias. The contract test `a_device_is_found_by_its_identifier_or_an_alias` of
  `crates/core-app/src/contract.rs` finds the device by it, in each adapter of the repository.
- Clause 17:
  `a_merged_device_split_by_hand_keeps_its_identifier_on_one_side_and_both_stay_apart`,
  `after_a_split_an_alias_goes_with_the_side_whose_evidence_it_came_with`,
  `a_device_merged_twice_and_split_once_keeps_the_alias_of_the_side_that_stays`,
  `an_alias_inherited_through_two_merges_goes_back_with_its_side`,
  `a_device_split_off_is_first_seen_at_its_own_earliest_sighting`,
  `an_undone_merge_of_one_serial_at_two_addresses_lasts_when_a_device_moves`.
- Clause 18: `a_merge_by_hand_names_devices_by_their_identifiers`,
  `a_correction_by_hand_matches_the_addresses_a_device_holds`,
  `a_merge_by_hand_names_a_device_by_an_alias`.
- Clause 19: `a_merge_by_hand_wins_over_a_contradiction`,
  `i6_devices_split_by_hand_stay_split_when_a_new_run_reports_them_again`,
  `a_merge_by_hand_after_a_split_keeps_the_identifier_of_the_device_seen_first`,
  `undoing_a_merge_by_hand_restores_both_devices`,
  `a_device_that_holds_both_sides_of_a_split_counts_for_the_stronger_one`,
  `a_merge_by_hand_names_devices_by_their_identifiers`,
  `a_merge_by_hand_one_side_of_which_matches_no_device_joins_the_devices_of_the_other`,
  `a_stored_merge_by_hand_joins_the_device_of_its_other_side_once_it_appears`,
  `a_merge_by_hand_whose_other_side_names_no_device_joins_the_devices_of_the_first`,
  `a_merge_by_hand_of_one_device_with_none_leaves_it_until_the_other_appears`.
- Clause 20: `an_undone_merge_of_one_serial_at_two_addresses_lasts_when_a_device_moves`.
- Clause 21:
  - in `links.rs`:
    `two_neighbours_announcing_one_chassis_id_that_names_no_device_are_two_placeholders`,
    `two_neighbours_announcing_one_management_address_that_names_no_device_are_two_placeholders`,
    `a_neighbour_with_an_unspecified_chassis_id_finds_its_device_by_its_management_address`,
    `a_neighbour_announcing_an_ipv4_mapped_address_finds_its_device_at_the_ipv4_address`,
    `a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder`,
    `a_neighbour_announcing_a_loopback_management_address_finds_its_device`,
    `a_neighbour_announcing_a_zoned_address_finds_its_device_at_the_address_without_the_zone`,
    `two_neighbours_announcing_one_zoned_link_local_chassis_id_are_two_placeholders`,
    `two_neighbours_announcing_one_zoned_link_local_management_address_are_two_placeholders`,
    `a_chassis_id_with_a_percent_after_no_ipv6_address_stays_as_written`,
    `a_neighbour_with_no_identifier_keeps_its_reporters_port_listed`,
    `a_neighbour_with_no_identifier_keeps_the_description_its_report_gives`,
    `a_neighbour_with_no_identifier_makes_no_port_shared`,
    `a_neighbour_with_no_identifier_neither_confirms_nor_contradicts_a_link`,
    `two_neighbours_announcing_one_virtual_mac_as_their_chassis_id_are_two_placeholders`,
    `every_form_of_a_virtual_mac_as_a_chassis_id_founds_no_placeholder`,
    `a_neighbour_known_only_by_a_virtual_mac_gives_no_link_and_keeps_its_reporters_port_listed`,
    `a_mac_of_the_documentation_range_as_a_chassis_id_is_one_placeholder`,
    `an_empty_address_beside_one_that_names_no_device_keeps_its_reporters_port_listed`;
  - in `targets.rs`: `two_neighbours_that_share_only_a_link_local_address_are_two_devices`,
    `a_neighbour_announcing_an_ipv4_mapped_address_is_queried_at_the_ipv4_address`,
    `a_neighbour_announcing_only_a_link_local_address_has_no_address`,
    `a_neighbour_announcing_a_zoned_address_is_queried_at_the_address_without_the_zone`,
    `a_neighbour_announcing_only_a_zoned_link_local_address_has_no_address`;
  - in `identity.rs`:
    `a_device_lists_no_unspecified_or_loopback_address_but_keeps_the_address_it_was_asked_at`,
    `r1_the_recorded_device_without_components_is_known_by_its_engine_id`.
- Clause 22, in `links.rs`:
  `two_neighbours_at_one_address_with_two_names_by_one_protocol_are_two_placeholders`,
  `the_second_neighbour_at_a_shared_address_is_the_placeholder_of_its_name`,
  `one_neighbour_reported_by_lldp_and_by_cdp_is_one_placeholder_in_either_order`,
  `names_announced_by_two_protocols_tell_no_two_placeholders_apart`,
  `a_neighbour_whose_address_names_two_placeholders_joins_the_one_founded_first`,
  `two_neighbours_with_two_chassis_ids_at_one_address_stay_two_placeholders`,
  `three_neighbours_at_one_address_with_three_names_are_three_placeholders`,
  `two_reports_that_share_a_chassis_id_are_one_placeholder_whatever_their_names`,
  `a_placeholder_whose_every_identifier_is_taken_joins_the_first_that_holds_its_first`,
  `a_name_finds_its_placeholder_whichever_protocol_reported_it`,
  `a_neighbour_whose_two_addresses_name_two_placeholders_joins_the_one_founded_first`,
  `a_placeholder_with_two_addresses_takes_the_one_that_sorts_first_as_text`,
  `a_chassis_id_that_names_one_placeholder_wins_over_an_address_that_names_another`,
  `identifiers_of_one_strength_that_each_name_another_placeholder_find_none`,
  `a_neighbour_without_a_name_does_not_contradict_a_placeholder_that_holds_names`,
  `the_placeholder_joined_by_one_that_does_not_stay_holds_its_identifiers`.
- Clause 23, in `links.rs`:
  `a_neighbour_whose_chassis_id_is_the_learned_mac_of_one_endpoint_ends_at_that_endpoint`,
  `a_neighbour_whose_chassis_id_two_devices_hold_as_their_learned_mac_is_a_placeholder`,
  `a_neighbour_whose_chassis_id_is_the_learned_mac_of_a_device_with_a_stronger_identifier_is_a_placeholder`,
  `a_neighbour_whose_chassis_id_is_the_learned_mac_of_an_endpoint_a_query_joined_is_a_placeholder`,
  and the golden path on the recordings of the Zyxel switch. That test is
  `r4_the_recorded_neighbour_that_is_not_queried_is_a_placeholder_at_a_one_sided_link` today, and
  takes a name that states the endpoint.

The case of *Out of scope* that this ADR leaves undecided stands in
`an_undone_merge_of_one_serial_at_two_addresses_lasts_when_a_device_moves` as the inventory
behaves today. A later decision may change that test.
