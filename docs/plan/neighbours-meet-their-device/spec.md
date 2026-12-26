# Spec: Each neighbour report keeps its reporter's port and meets the one end it stands for

<!-- Planned on 2026-12-26 from three backlog entries and one finding of step 2.1. The session of
     step 2.1 verified the entries in the code at origin/main 1764f5d, with made-up observations
     derived through the topology. The maintainer answered its questions Q1 to Q7 on 2026-12-26,
     and every recommendation stands: Q1 a, Q2 a, Q3 a, Q4 a, Q5 a, Q6 a, Q7 a. Every value below
     is a documentation value: RFC 5737 and RFC 3849 addresses, `fe80::1`, and made-up names,
     chassis IDs, and port names. -->

## Problem

An operator and a security team read the topology to learn which device sits behind which port.
Four things in it overstate or leave out what the neighbours reported.

- A port is missing where its only report names a neighbour by nothing that identifies a device,
  such as a link-local management address alone. A port that two neighbours were reported at,
  one of them known by nothing, is not listed as shared. The reporter did report the port.
- Two neighbours that no device holds and that announce one routable address, such as a shared
  virtual address, are one placeholder, also where their names differ. The topology then shows
  one device where there are two, and that placeholder gathers the identifiers of both.
- Conversely, one neighbour reported once by LLDP with its chassis ID and once by CDP without one
  is two placeholders. Its reporter's port is then marked shared, though one neighbour sits
  behind it. Step 2.1 found this case (finding F1). No backlog entry held it.
- An operator who filters the links by a placeholder of the kind address finds nothing where the
  address is written in another form than the topology lists it, such as
  `address:::ffff:192.0.2.10` for the placeholder `address:192.0.2.10`, or
  `address:2001:db8::10%eth0` for `address:2001:db8::10`.

## Solution

- Each report that names its neighbour by anything names its reporter's port, which the ports
  of the topology then list, with its description. A report that names its neighbour by nothing
  that identifies a device counts as no neighbour of that port. So it alone makes no port shared.
- A report of a neighbour that no device holds finds its placeholder as a report finds a device:
  by the strongest identifier that names exactly one placeholder, unless the two contradict. Two
  neighbours that share an address and announce two names by one protocol are two placeholders.
  One neighbour reported by LLDP and by CDP is one placeholder, and its port is not shared.
- The filter of the links by a placeholder reads an address in its canonical form, as the
  topology lists it. Every adapter of the inquiry reads it alike.

## Existing behaviour

- A report whose neighbour is left with no identifier gives no link and no placeholder. The test
  `a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder` of the links
  pins it. It stays. That test does not assert the ports, so ticket 02 writes them.
- A report that names no neighbour at all, without a chassis ID, an address, or a name,
  gives nothing, its port included. The test `a_report_that_names_no_neighbour_is_dropped`
  of the links pins it. It stays. The one entry of an empty list is such a report.
- Several neighbours reported at one port make it shared. The test of the links
  `t6_several_neighbours_behind_one_port_are_each_recorded_and_the_port_is_shared` pins it. It
  stays.
- A device that reports only neighbours left with no identifier counts as not reporting today.
  Step 2.1 showed that nothing observable reads that: a device whose reports were all dropped
  has no link that another link could contradict. A link that such a device does not report
  stays one-sided. Ticket 02 pins it.
- A neighbour that no device holds is a placeholder named by its best identifier, as
  `<kind>:<value>`. The tests of the links whose names begin with `t4_` and `r4_` pin it, and so
  do the four tests of clause 21 of the proposed API-devices-merge-by-identifier-strength that
  begin with `two_neighbours_announcing_`. They stay, but for one id, which no test pins: a
  neighbour without a chassis ID that announces several addresses is named today by the address
  reported first, and after ticket 03 by the one that sorts first as text, so
  `address:198.51.100.10` before `address:198.51.100.9`. Each id stays the kind and the value of
  one of the placeholder's own identifiers, so the lookup of a device by a hand-set end
  (ARC-hand-set-links-are-corrections §4) still works.
- Two neighbours that share one address and differ in their names are one placeholder today. Two
  reports of one neighbour that differ in their best identifier are two placeholders today. No
  test pins either. Both change.
- A link of two protocols between the same two ends is one link. The tests of the links that
  begin with `t3_` pin it. They stay.
- The filter of the links by a device or a placeholder, with or without a scope, is pinned by the
  REST test `a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope` and by the
  tests of the topology in `app`. They stay.
- The device lookup of a neighbour in `core-model` stays as it is. A neighbour that announces an
  address a device was asked at finds that device, also under another name.

Nothing is stored in a new form, and nothing stored is rewritten. Each derivation reads the stored
reports through the new rules, and the filter reads its query through them. There is no legacy
data.

## Goals served

- G-8: one link per pair of ends the system can tell apart, with every report as evidence. Two
  neighbours it can tell apart are two ends, and one neighbour is one end.
- G-5: weak identifiers alone never merge two devices. A placeholder found by a weak identifier is
  a lookup, not a merge (the maintainer's reading under Q4 a). Two placeholders that a name tells
  apart stay two.
- Q-3: a port marked shared behind one neighbour, a placeholder standing for two devices, and a
  filter that misses a listed link all overstate or understate what the reports say.

## User stories

1. As an operator, I want each port a device reported at to be listed, so that I see every port
   that has a neighbour, also one known by nothing that identifies a device.
2. As a security team, I want a port marked shared only where two neighbours the system can tell
   apart sit behind it, so that one neighbour reported by two protocols is not read as two.
3. As a security team, I want two neighbours that announce one virtual address under two names to
   be two placeholders, so that the topology never shows one device where there are two.
4. As an operator, I want one neighbour reported by LLDP with its chassis ID and by CDP without it
   to be one placeholder, so that its links and its port count once.
5. As an operator, I want the name of a placeholder not to depend on which report was stored
   first, where one neighbour is reported by several, so that the same neighbour keeps its name.
6. As an operator, I want the filter of the links by `address:::ffff:192.0.2.10` to find the links
   of the placeholder `address:192.0.2.10`, so that I find a link by the address I typed.

## Implementation decisions

- **The port of a report with no identifier (E1, Q2 a).** The topology records the reporter's port
  of each report that names its neighbour by anything, with its description, before it drops a
  report whose neighbour is left with no identifier. Such a report adds no neighbour to the port.
  Whether its reporter counts as reporting stays unobserved, and the tests decide only what is
  observable. The architecture overview states the rule in the entry of `mod-topology`. Clause
  21 of the proposed API-devices-merge-by-identifier-strength says nothing about the port, so Q2
  a needs no clause. The ticket of the clause asks the maintainer whether clause 21 shall state
  the port all the same.
- **How a report finds its placeholder (E2, Q3 a; F1, Q4 a).**
  - A report of a neighbour that no device holds finds its placeholder by the rule of the device
    lookup of `core-model`: its strongest identifier that names exactly one placeholder, unless
    the report and that placeholder contradict. Where several of its identifiers of one
    strength each name exactly one placeholder, and not the same one, the report finds none so.
  - They contradict where both hold values of one strong or medium kind and share none, as the
    device lookup does today for the kinds stronger than the one that names. A report and a
    placeholder that share a chassis ID do not contradict, whatever their names. Where no such
    kind decides, they contradict where both hold names reported by one protocol and share none
    of them. Names of two protocols never contradict, since LLDP's system name and CDP's device
    ID are different fields of no fixed format. A name names each placeholder that holds it,
    whichever protocol reported it.
  - A report that finds no placeholder so, and whose identifiers name several placeholders,
    joins the one founded first of those it does not contradict. A report that contradicts
    each of them founds one.
  - A report that finds no placeholder founds one.
  - A placeholder's identifier must be the kind and the value of one of its identifiers.
    `mod-topology` must write it once all reports are read, to the placeholders in the order
    they were founded. Each takes the first of its identifiers that no earlier placeholder
    took: a chassis ID, then an address, then a name, and within one kind the value that
    sorts first as text.
  - No id takes a suffix, since a suffixed id names no identifier a device could hold.
    - A placeholder each of whose identifiers an earlier placeholder took does not stay: its
      reports join the placeholder founded first that holds its first identifier of that order
      (question 3 of ticket 01, answer a).
  - The doc of a placeholder in `core-model` drops "its best identifier" for the rule. That is no
    ADR.
- **Where that rule is decided (Q5 a).** A new clause of the proposed
  API-devices-merge-by-identifier-strength, beside clause 21, and its *Applies to*. A ticket with
  the human drafts it in a commit of ADRs only, and stops for the maintainer's reading. The
  clause's *Enforcement* names the tests of the implementing ticket by the names that ticket
  fixes, so that no implementing session changes the ADR. The ticket also carries the questions
  the clause has to settle and the session could not: a report whose identifiers name several
  placeholders, the port of clause 21, and a placeholder each of whose identifiers an earlier
  placeholder took.
- **The filter by a placeholder (E5, Q6 a).** The core writes the placeholder of a link filter in
  canonical form, at the links of its inquiry, before the store. The function that writes a
  placeholder's text moves from `mod-topology` to `core-model`, so that the topology and the
  filter share it. Each placeholder end of the kind address that a store holds is already
  canonical, so neither store changes. A value without `:`, and one of another kind, stay as
  written. The REST adapter keeps the query as typed. The filter finds whatever id the rule above
  gives, since that id stays the kind and the value of one of the placeholder's identifiers.
- The architecture overview gets a sentence for each rule: the port and the placeholder in the
  entry of `mod-topology`, and the filter in the entry of `core-app`.

## Testing decisions

- The tests of the links in `mod-topology` decide the port and the placeholder, through the
  topology's `Deriver`, beside the tests of clause 21. Each new one cites what the tests of clause
  21 beside it cite, `Verifies: API-devices-merge-by-identifier-strength G-8 Q-3`. Citing an ADR
  changes no ADR.
- A CDP report in those tests is built as the tests of two protocols build one, by the helper that
  sets the protocol to CDP.
- The REST tests of the links in `app` decide the filter, beside
  `a_filter_of_links_by_an_end_without_a_scope_matches_in_every_scope`. Each new one cites what
  that test cites, `Verifies: API-rest-on-axum-with-tokens`.
- No existing test of the links, the topology, or the REST lists changes an assertion. Each
  ticket's criteria say so by a search of its diff.

## Out of scope

- The SNMP adapter's reading of CDP: the long form of a CDP device port, and the addresses past
  the first of a CDP neighbour. Both stay in the backlog, since the first CDP vendor is not near
  (Q7 a, 2026-12-25). The plan's commits correct the text of the first entry.
- The device lookup of a neighbour by a weak identifier in `core-model`, the device-side twin of
  E2. Clause 8 of API-devices-merge-by-identifier-strength already narrows it, and Q3 asks only
  about placeholders.
- A link set by hand whose end names a placeholder by an identifier other than its id. It stays
  as named (ARC-hand-set-links-are-corrections §4), as it does today.
- Writing a placeholder end in canonical form at the REST intake (not Q3 c of mapped-addresses),
  and any change of either store. The SQLite store stays unchanged.
- Credential code, which no ticket touches (DEV-agent-harness-of-three §11).
- Any change of the specification, of an accepted ADR, or of the status of any ADR.

## ADR impact

- Bind the work, as `scripts/sensor-binding-adrs.sh --sections --path` lists them for the paths of
  the tickets: API-derive-per-wave, API-devices-merge-by-identifier-strength (proposed, clauses 8
  and 21), API-lists-in-force-by-order, API-rest-on-axum-with-tokens, API-snmp-through-proto-snmp,
  ARC-collector-between-core-and-protocols, ARC-hand-set-links-are-corrections (clause 4),
  ARC-ports-and-adapters, ARC-protobuf-schemas, ARC-synchronous-core,
  ARC-topology-derives-after-the-inventory (clause 4), OPS-rust-toolchain-with-fuzzing,
  SEC-credentials-sealed-in-sqlite, NUC-adrs-are-named-by-category, NUC-design-is-revised, and
  NUC-documents-are-fixed, and by their prose DEV-agent-harness-of-three,
  NUC-decisions-are-proposed-then-accepted, NUC-decisions-cite-tests, NUC-large-work-is-planned,
  and NUC-main-only-via-pr.
- The rule of the placeholder needs a new clause of the proposed
  API-devices-merge-by-identifier-strength before its implementation (Q5 a). Ticket 01 drafts it
  with the human, in a commit of ADRs only, and the implementing ticket waits for it. Only the
  maintainer decides it and changes the ADR's status (DEV-agent-harness-of-three §1).
- The port of a report with no identifier needs no clause (Q2 a). Ticket 01 asks whether clause 21
  shall state it anyway. A yes is the same commit of ADRs only, with the human.
- The filter needs no ADR: ARC-topology-derives-after-the-inventory §4 says only that the filter
  takes a device or a placeholder at either end, and it stays true. The filter is not in
  ARC-hand-set-links-are-corrections §7.
- No accepted ADR changes, and no unattended ticket changes an ADR, proposed or accepted.
