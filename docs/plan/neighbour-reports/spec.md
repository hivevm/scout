# Spec: Neighbour reports name the right devices

<!-- Planned from three backlog entries, whose state the questions of step 2.1 of plan-feature
     verified against main at 6bf54c8 on 2026-12-25. The maintainer answered the twelve questions
     on 2026-12-25 with every recommendation, and the five questions of the plan's review the same
     day. The ticket cites the questions before the spec by number. The two entries on CDP stay in
     the backlog. -->

## Problem

A security team reads the links and the devices the system derives from the neighbours that
devices report. Some reports name an end that the system gets wrong:

- A neighbour may announce an address that names no single device: the unspecified address, its
  IPv4-mapped form, or a link-local address. The system takes it for an identifier. Two
  neighbours that announce the same such address meet as one placeholder, so one placeholder
  stands for two devices. In a run, the two reports count as one device, so a neighbour that is
  excluded or already taken keeps the other from being queried.
- An unspecified chassis ID does the same. It also keeps a valid management address from finding
  its device, once that device holds a chassis ID, because the lookup reads the two chassis IDs as
  a contradiction.
- A neighbour that announces an address in its IPv4-mapped form does not find its device at the
  IPv4 address.
- A device lists the unspecified address among its addresses where an observation stored before
  the adapter left it out still holds it.

## Solution

Once this is done:

- an address that names no single device identifies nothing, in the links and in a run, also in
  the observations stored before;
- a device lists no unspecified or loopback address among its own, also from the observations
  stored before;
- an address in its IPv4-mapped form names the device at the IPv4 address.

## Existing behaviour

- The SNMP adapter leaves the unspecified address out of a neighbour's management addresses, and
  the unspecified and loopback addresses out of a device's own. The adapter keeps both filters.
  Its tests of the neighbours pin the first, and that a loopback management address of a
  neighbour stays. Its tests of the inventory pin the second.
- `mod-topology` makes every non-empty chassis ID, every management address, and every name an
  identifier of a neighbour. Its tests of the links pin how a report finds its device and its
  placeholder.
- `mod-discovery` counts two reports that share an address as one device. Its tests of the targets
  pin that.
- `mod-inventory` lists the addresses a device was asked at together with those it lists, and
  filters none. Its test `an_address_a_device_lists_recognizes_no_device` pins that a listed
  loopback address is listed. The test is about clause 8, not about loopback, so ticket 01 gives
  it a listed address of a documentation range and keeps its claim. The R1 test of the SNMPv2c
  recording pins nothing about the addresses.
- A port of an end set by hand names its interface by index, else by name
  (ARC-hand-set-links-are-corrections §4). It stays as it is.

Stored observations are evidence and stay as stored; no migration rewrites them. The domain
modules read them through the new rule at each derivation, so a database written before the rule
needs nothing. The next complete list of a subject replaces a bad one anyway.

Two changes are visible beyond the entries:

- A neighbour that announces an address in its IPv4-mapped form is queried at the IPv4
  address, where that lies in an allowed range and in no exclusion. Today no job queries
  it, because an IPv4 range does not hold the mapped form. An exclusion of the IPv4 address
  keeps it out as well.
- A neighbour whose only identifier was an address that names no device forms no link and no
  placeholder (question 5). G-8 forms links per pair of ends it can tell apart, and such an end
  cannot be told apart.

A link set by hand that names a placeholder by such an identifier keeps its end as named
(ARC-hand-set-links-are-corrections §4); the placeholder itself is no longer listed.

A device keeps listing the link-local addresses it reports among its own, as today.

## Goals served

- G-8: a link ends at the right device and port, and two neighbours are never one placeholder by
  an address that names neither.
- G-2: a run follows each neighbour that its reports name, and none keeps another from its query.
- Q-3: one placeholder standing for two devices overstates.
- G-4 and G-16: the inventory lists no unspecified or loopback address among a device's own.

## User stories

1. As a security team, I want two neighbours that announce the same unspecified or link-local
   address to stay two ends, so that a link never joins devices that are not connected.
2. As a security team, I want a neighbour with an unspecified chassis ID to find its device by its
   management address, so that the link ends at the device and not at a placeholder.
3. As an operator, I want a run to query each neighbour in the allowed ranges, also where it shares
   a link-local address with an excluded one, so that discovery misses no device (G-2).
4. As a security team, I want a neighbour that announces an IPv4-mapped address to find its device
   at the IPv4 address, so that one device is not shown twice.
5. As an operator, I want a device to list no unspecified or loopback address among its own,
   also from a database written before the adapter left them out, so that the inventory lists
   addresses that reach it.

## Implementation decisions

- **What names no device** (questions 3 and 6, and question 5 of the review). `core-model`
  decides it in one place, by two questions: whether an address names no device, for an
  identifier of a neighbour and an address of a report, and whether a device's own list leaves an
  address out:
  - an address is read in its canonical form, so an IPv4-mapped address counts as its IPv4
    address, everywhere the rule reads it;
  - the unspecified address, its IPv4-mapped form, and a link-local address name no device as an
    identifier of a neighbour or as an address of a report in a run, in IPv4 and IPv6;
  - a loopback address stays among a neighbour's identifiers, as today, because the simulated
    devices live on loopback addresses;
  - a device's own list leaves out only the unspecified and loopback addresses, its IPv4-mapped
    forms included. It keeps a link-local address: a listed address recognizes no device
    (clause 8 of API-devices-merge-by-identifier-strength), and the device does hold it;
  - the inventory lists a kept address in the form the device lists it; the canonical form decides
    only whether it is left out;
  - an address a device was asked at always stays, as the identifier it was asked by.
- **Where the rule acts** (question 4). The domain modules apply it where they read:
  - `mod-topology` drops a chassis ID that reads as such an address, and each such management
    address, from a neighbour's identifiers, before the lookup and before a placeholder;
  - `mod-discovery` drops such an address from a report's addresses, so it joins no two reports;
  - `mod-inventory` drops an unspecified or loopback address from the addresses a device lists.

  The adapter's filters stay. No stored observation is rewritten or deleted.
- **A neighbour left with no identifier** (question 5) gives no link and no placeholder.
- **The rule in a decision** (question 11). A clause of the proposed ADR
  API-devices-merge-by-identifier-strength states what names no device, beside its clause on a
  virtual MAC address. The ADR is still proposed, so the clause goes there rather than into a new
  ADR. The clause is the maintainer's to decide, so ticket 01 submits it in a commit of ADRs only
  and stops for the maintainer's review before it implements anything.
- **Where the rule is stated besides.** The doc of a device's addresses in `core-model` states
  what a device lists, so it takes the rule. The comment on the management addresses of the
  schema `topology.neighbor/1` and the docs of the adapter's two filters state what a reporter
  leaves out; the adapter's filters stay, so they stay.

## Testing decisions

- Generated observations decide every criterion (Q-6). No recorded device has shown entries 1
  or 2; a recording of one is later work, not a criterion (question 10).
- The seams are the existing ones: the derivation of `mod-topology` from its reports and devices,
  the planning of a run of `mod-discovery`, and the derivation of `mod-inventory`. The new tests
  copy the tests of the links, the targets, and the identity next to them.
- The R1 test of the SNMPv2c recording pins that its device lists no unspecified address. The
  recording stays unedited.
- Each test splits the facts across reports where the rule names a device, per the convention on a
  rule about a device.
- Test addresses are made up: documentation ranges and the generic link-local, unspecified, and
  loopback forms. No value of a real device enters a test.

## Out of scope

- A placeholder joined by a weak identifier alone, such as a routable address two neighbours
  share (question 7). It stands in the backlog.
- Rewriting or deleting stored observations, and the lists a subject no longer asked keeps.
- CDP, later work: reading every address of a neighbour, and a port named by the long form. Both
  stand in the backlog. The first CDP vendor is not near (question 4 of the review), and the long
  form needs a field for `ifDescr` in the inventory's interfaces first (question 1 of the review).
- How an end set by hand names its port.
- FDP and EDP.

## ADR impact

- Bind the work, as `scripts/sensor-binding-adrs.sh --sections --path` lists them for the paths
  of the ticket: API-devices-merge-by-identifier-strength (proposed), API-lists-in-force-by-order,
  ARC-collector-between-core-and-protocols, ARC-hand-set-links-are-corrections,
  ARC-ports-and-adapters, ARC-protobuf-schemas, ARC-synchronous-core,
  ARC-topology-derives-after-the-inventory, NUC-adrs-are-named-by-category,
  NUC-decisions-are-proposed-then-accepted, NUC-design-is-revised, NUC-documents-are-fixed,
  OPS-rust-toolchain-with-fuzzing, SEC-credentials-sealed-in-sqlite, and by their prose
  API-derive-per-wave, DEV-agent-harness-of-three, NUC-decisions-cite-tests,
  NUC-large-work-is-planned, and NUC-main-only-via-pr.
- No new ADR. Ticket 01 adds the clause on what names no device to the proposed
  API-devices-merge-by-identifier-strength in a commit of ADRs only, and stops for the
  maintainer's review of it before it implements anything
  (NUC-decisions-are-proposed-then-accepted §3). Its tests go under *Enforcement* in a second
  commit of ADRs only (NUC-decisions-are-proposed-then-accepted §4). The rule is cheap to
  reverse, so it needs no ADR of its own.
