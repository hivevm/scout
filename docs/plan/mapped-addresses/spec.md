# Spec: An IPv4-mapped address counts as its IPv4 address wherever the system reads one

<!-- Planned on 2026-12-26 from the six backlog entries on the form of an address that ticket 07
     of the revision of 2026-12-25 left behind. The maintainer answered questions Q1 to Q7 of the
     session that verified them on 2026-12-26, and every recommendation stands. Every address
     below is a documentation value (RFC 5737, RFC 3849, link-local `fe80::1`). -->

## Problem

Since ticket 07 of the revision of 2026-12-25, a scope range holds each address in its canonical
form, and a neighbour's management address counts in its canonical form. Two places still read an
address as written, and one reads a zoned address as no address at all.

- An operator who writes a range or an exclusion that touches the IPv4-mapped block
  `::ffff:0:0/96` gets one of three results, none of which says why.
  - A range with one end in the block, such as the prefix `::/80`, is refused with a 400 whose
    message says only that the text is "no address, range, or prefix". It was accepted before
    ticket 07.
  - A range that spans the block, such as the exclusion `::/0`, holds none of the block's
    addresses, yet lists them among its addresses in mapped form. No caller lists the addresses of
    so wide a range today, but the two readings disagree.
  - The block itself, written as an exclusion, becomes the IPv4 range `0.0.0.0` to
    `255.255.255.255`. Nothing tells the operator that this keeps every IPv4 address out.
- A neighbour that announces a chassis ID with a zone, such as `fe80::1%eth0`, names no device,
  since a link-local address names none. The system reads it as a value that is no address. So two
  neighbours that both announce it meet as one placeholder, and a security team reads one device
  where there are two.
- An operator who sets a link by hand to the placeholder `address:::ffff:192.0.2.10` sees it stand
  apart from the reports that derive the placeholder `address:192.0.2.10`. The link set by hand
  takes in none of those reports as evidence, and it names a placeholder the placeholder list
  lacks.

## Solution

- An operator who writes a range with one end in the IPv4-mapped block gets a 400 that names the
  block as the reason, and says to write the IPv4 range instead.
- A range that spans the block is accepted. Its addresses skip the block, as its reading of what
  it holds already does. So the two readings agree.
- The block written as an exclusion keeps every IPv4 address out, as a mapped address counts as
  its IPv4 address. A test pins that this is intended.
- A chassis ID or a management address with a zone counts without its zone. A link-local address
  with a zone names no device, so two neighbours that announce one are two placeholders by their
  names. An address with a zone that names a device counts as that address.
- A link set by hand to a placeholder of the kind address counts in the address's canonical form.
  It takes in the reports of the same two ends. Where a report derives that placeholder, the end
  names the placeholder the list holds. That reads clause 4 of an accepted ADR, and the maintainer
  decided that reading on 2026-12-26.

## Existing behaviour

- A range holds each end in its canonical form, and a range whose ends then differ in family is
  refused. The unit tests of the ranges in `core-model` pin both, among them that a range running
  from outside the block into it is refused. That refusal stays.
- A range of IPv4 or of IPv6 outside the block lists its addresses in ascending order. The same
  unit tests pin it. It stays.
- A scope written in IPv4-mapped form is listed by its IPv4 addresses, through the REST adapter
  and from a scope body recorded before ticket 07. A REST test and a test of the SQLite adapter
  pin both. They stay.
- A chassis ID or a management address that names no device is no identifier of a neighbour. The
  tests of the links in `mod-topology` pin it for the unspecified and link-local addresses
  without a zone, and the tests of the targets in `mod-discovery` pin it for a report. They stay.
- A link set by hand to the placeholder of an address ends at the device that holds the address as
  written, else at the device of its canonical form, else stays as named. The tests of the links
  pin the first two. They pin the third for the placeholder of a chassis ID and for a device end,
  and both stay. The third changes for the placeholder of an address, by the maintainer's answer
  of 2026-12-26 to ticket 03, and that changes no assertion.

Stored observations and stored scopes stay as stored, and nothing rewrites them. Each derivation
reads them through the new rule, so a database written before needs nothing. One stored scope
whose range runs into or out of the block fails to load since ticket 07. The maintainer confirmed
on 2026-12-26 that no stored scope holds one (see *Out of scope*).

## Goals served

- G-1: what a range and an exclusion hold is what the run queries and keeps out.
- G-8: a link ends at the right placeholder, and two neighbours are never one placeholder by a
  zoned address that names neither.
- G-13: a link set by hand takes in the reports of its own two ends.
- Q-3: a 400 names its reason, and one placeholder standing for two devices overstates.

## User stories

1. As an operator, I want a range that runs into the IPv4-mapped block refused with its reason,
   so that I write its IPv4 range instead of guessing what is wrong.
2. As an operator, I want the exclusion `::/0` to keep every IPv6 address out and no IPv4 address,
   so that "no IPv6" means what it says.
3. As an operator, I want the exclusion `::ffff:0:0/96` to keep every IPv4 address out, so that a
   mapped address counts as its IPv4 address there too.
4. As a security team, I want two neighbours that announce one zoned link-local chassis ID to be
   two placeholders, so that the topology never shows one device where there are two.
5. As an operator, I want a neighbour that announces a routable management address with a zone to
   find the device at that address, so that a zone local to the announcer splits no device.
6. As an operator, I want a link I set by hand to a mapped address to take in the reports of the
   same ends, so that the link names its evidence, and the placeholder the list holds where a
   report derives it.

## Implementation decisions

- A scope range keeps refusing a range with one end in the IPv4-mapped block. The REST adapter
  names the block as the reason of its 400, beside the text it read, and the advice to write the
  IPv4 range (Q4 b).
- A range that spans the block stays accepted. Its list of addresses skips the block, so that it
  agrees with what the range holds. Its size counts what that list yields, so that the limit of
  65,536 addresses counts the addresses a run would query. So a small range across the block may
  be an allowed range (the maintainer, 2026-12-26).
- The block written as a prefix stays the whole IPv4 space, in a range and in an exclusion. That
  is intended (the maintainer, Q4).
- `core-model` drops the zone of an IPv6 address both where it decides what names no device and
  where it reads the canonical form of an address, so the two readings stay alike (Q6 a). A zone
  is local to the announcing device, and so it names nothing elsewhere. A value that is no IPv6
  address before its `%` stays as written. A link set by hand to the placeholder of an address
  with a zone thereby ends at the device of the address without it.
- `mod-topology` reads a placeholder end of the kind address of a link set by hand in its
  canonical form, both as its key and as the end it lists (Q3 a). Stored corrections are covered,
  since nothing is rewritten. The REST adapter keeps the end as typed at intake (not Q3 c).
- The architecture overview gets a sentence in the entry of `core-model` for each of the first two
  rules, and one in the entry of `mod-topology` for the third.

## Testing decisions

- The unit tests of the ranges in `core-model` decide the range rules, beside the existing tests
  of the mapped block. They carry no marker, as none of them does.
- The REST tests of the scopes in `app` decide the 400 and its reason, and the listing of the
  block as an exclusion, beside the test of a scope in mapped form.
- The tests of the links in `mod-topology` decide the zone and the hand-set end, through the
  topology's derivation, beside the tests of what names no device and of a placeholder end at a
  mapped address. The tests of the targets in `mod-discovery` decide the zone in a report.
- Each new test cites what the tests beside it cite. Citing an ADR changes no ADR.

## Out of scope

- A device founded at an IPv4-mapped address before ticket 07. The maintainer confirmed on
  2026-12-26 that no store holds such a device (Q2 a). No new one is founded since ticket 07, so
  the backlog entry is deleted without code.
- A stored scope range that runs into or out of the block, and the listing of every scope failing
  on it. The maintainer confirmed on 2026-12-26 that no stored scope holds such a range (Q5 c).
  Writing the scope again under its name repairs one. The SQLite adapter stays as it is.
- Writing a placeholder of the kind address in canonical form at the REST intake (Q3 c), and the
  REST filter of links by an end, which compares as written.
- A neighbour report dropped for naming no device, which takes its reporter's port out, and two
  neighbours that share only a weak identifier. Both stay in the backlog (Q7).
- Any change of the specification: G-1 and the decisions on ranges stay as they are.

## ADR impact

- Bind the work, as the sensor of the binding ADRs lists them by path for the paths of the
  tickets: API-devices-merge-by-identifier-strength (proposed, clause 21),
  ARC-hand-set-links-are-corrections (clauses 4 and 5), API-rest-on-axum-with-tokens,
  API-lists-in-force-by-order, API-derive-per-wave, API-snmp-through-proto-snmp,
  ARC-collector-between-core-and-protocols, ARC-ports-and-adapters, ARC-protobuf-schemas,
  ARC-synchronous-core, ARC-topology-derives-after-the-inventory, OPS-rust-toolchain-with-fuzzing,
  SEC-credentials-sealed-in-sqlite, NUC-design-is-revised, and NUC-documents-are-fixed. By their
  prose, DEV-agent-harness-of-three, NUC-decisions-are-proposed-then-accepted,
  NUC-decisions-cite-tests, NUC-large-work-is-planned, and NUC-main-only-via-pr bind it too.
- Tickets 01 and 02 need no ADR. They implement within clause 21 of the proposed
  API-devices-merge-by-identifier-strength, which says that `core-model` reads an address in its
  canonical form and that a link-local address names no device. They change no ADR, proposed or
  accepted.
- Ticket 03 reads clause 4 of the accepted ARC-hand-set-links-are-corrections, "An end that no
  device holds must stay as named". The maintainer answered on 2026-12-26 that "as named" means
  the named identifier, read in its canonical form, as clause 21 reads an address. So no ADR is
  needed, and ticket 03 implements within both clauses. No session changes either ADR or its
  status.
