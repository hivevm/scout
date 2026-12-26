# Ticket: A report finds the placeholder it stands for

<!-- Cut from docs/plan/neighbours-meet-their-device/spec.md on 2026-12-26. Made from the backlog
     entry "Two neighbours that share only a weak identifier meet as one placeholder", under
     docs/backlog/ by the slug of that title, which the commit that files this ticket deletes, and
     from finding F1 of step 2.1, the converse, which no entry held. The maintainer answered Q3
     (a), Q4 (a), and Q5 (a) of step 2.1 on 2026-12-26. Every value here is a documentation
     value. -->

## What to build

A report of a neighbour that no device holds meets the one placeholder it stands for. Two
neighbours that share an address and announce two names by one protocol are two placeholders. One
neighbour reported by LLDP with its chassis ID and by CDP without one is one placeholder, and its
reporter's port is not shared.

The rule is clause 22 of the proposed API-devices-merge-by-identifier-strength, which ticket 01
adds and the maintainer reads before this ticket starts. This ticket implements it and changes no
ADR. In short, as the spec's *Implementation decisions* state it:

- A report finds its placeholder by its strongest identifier that names exactly one placeholder,
  unless the two contradict. Where several of its identifiers of one strength each name exactly
  one placeholder, and not the same one, the report finds none so. A strong or medium kind of
  which both hold values and share none contradicts. A report and a placeholder that share a
  chassis ID do not contradict, whatever their names. Where no such kind decides, they
  contradict where both hold names reported by one protocol and share none of them. Names of two
  protocols never contradict. A name names each placeholder that holds it, whichever protocol
  reported it.
- A report that finds no placeholder so, and whose identifiers name several placeholders,
  joins the one founded first of those it does not contradict. A report that contradicts
  each of them founds one.
- A report that finds no placeholder founds one.
- A placeholder's identifier must be the kind and the value of one of its identifiers.
  `mod-topology` must write it once all reports are read, to the placeholders in the order
  they were founded. Each takes the first of its identifiers that no earlier placeholder
  took: a chassis ID, then an address, then a name, and within one kind the value that
  sorts first as text.
- No id takes a suffix. A placeholder each of whose identifiers an earlier placeholder took does
  not stay: its reports join the placeholder founded first that holds its first identifier of
  that order (question 3 of ticket 01, answer a).

Where it goes:

- `placeholder` and `Built::add` in `crates/mod-topology/src/lib.rs`. The placeholder keeps which
  protocol reported each of its names. The ends of links and ports read the ids once they are
  written, so that a link, a port's neighbours, and the placeholder list name each placeholder
  alike. An end set by hand stays as named (spec, *Out of scope*).
- The doc of `Placeholder` in `crates/core-model/src/topology.rs` drops "its best identifier" for
  the rule, and cites clause 22.
- The module doc of `mod-topology` and its entry in `docs/ARCHITECTURE.md` state the rule.
- The device lookup of `core-model` stays as it is (spec, *Out of scope*).

## Acceptance criteria

All by LLDP unless named, at the device A, and with no device that holds any neighbour named.

- [ ] Given a report from A at `ge1` of a neighbour with the address `198.51.100.7` and the name
      `alpha`, and one at `ge2` with `198.51.100.7` and `beta`, when the topology is derived, then
      it lists two placeholders, `address:198.51.100.7` holding `alpha`, and `name:beta` holding
      `198.51.100.7` and `beta`; the link at A `ge1` ends at the first and the one at A `ge2` at
      the second. The test
      `two_neighbours_at_one_address_with_two_names_by_one_protocol_are_two_placeholders` decides
      it, and fails before the change.
- [ ] Given the same two reports stored in the other order, when the topology is derived, then
      `address:198.51.100.7` holds `beta`, and `name:alpha` holds `alpha`. The test
      `the_second_neighbour_at_a_shared_address_is_the_placeholder_of_its_name` decides it, and
      fails before the change.
- [ ] Given a report from A at `ge1` by LLDP of a neighbour with the chassis ID `chassis-z`, the
      address `198.51.100.8`, and the name `zeta`, and one at `ge1` by CDP with `198.51.100.8` and
      `zeta`, both naming the neighbour's port `ge1`, when the topology is derived, then it lists
      one placeholder, `chassis-id:chassis-z`, holding all three identifiers, and one link at
      A `ge1` with both reports as its evidence, and the port A `ge1` is not shared; and the same
      holds with the CDP report stored first. The test
      `one_neighbour_reported_by_lldp_and_by_cdp_is_one_placeholder_in_either_order` decides it,
      and fails before the change.
- [ ] Given a report from A at `ge1` by LLDP of a neighbour with `198.51.100.9` and the name `eta`,
      and one at `ge1` by CDP with `198.51.100.9` and the name `theta`, when the topology is
      derived, then it lists one placeholder, `address:198.51.100.9`, holding both names. The test
      `names_announced_by_two_protocols_tell_no_two_placeholders_apart` decides it. It passes
      before the change and pins what must stay.
- [ ] Given the two reports of criterion 1, and a third from A at `ge3` of a neighbour that
      announces `198.51.100.7` alone, when the topology is derived, then it lists the two
      placeholders of criterion 1, and the link at A `ge3` ends at `address:198.51.100.7`, the one
      founded first; the report joins the one founded first. The test
      `a_neighbour_whose_address_names_two_placeholders_joins_the_one_founded_first` decides it,
      and fails before the change.
- [ ] Given the two reports of criterion 1, and a third from A at `ge3` with
      `198.51.100.7` and the name `gamma`, when the topology is derived, then it lists
      three placeholders, `address:198.51.100.7`, `name:beta`, and `name:gamma`, and the
      link at A `ge3` ends at `name:gamma`. The test
      `three_neighbours_at_one_address_with_three_names_are_three_placeholders` decides it,
      and fails before the change.
- [ ] Given a report from A at `ge1` of a neighbour with the chassis ID `chassis-x` and the
      address `198.51.100.10`, and one at `ge2` with `chassis-y` and `198.51.100.10`, when the
      topology is derived, then it lists the two placeholders `chassis-id:chassis-x` and
      `chassis-id:chassis-y`. The test
      `two_neighbours_with_two_chassis_ids_at_one_address_stay_two_placeholders` decides it. It
      passes before the change and pins what must stay.
- [ ] Given a report from A at `ge1` of a neighbour with the chassis ID `chassis-w` and the name
      `omega`, and one at `ge2` with `chassis-w` and the name `psi`, when the topology is derived,
      then it lists one placeholder, `chassis-id:chassis-w`, holding both names. The test
      `two_reports_that_share_a_chassis_id_are_one_placeholder_whatever_their_names` decides it.
      It passes before the change and pins what must stay.
- [ ] Given five reports from A of a neighbour at `198.51.100.11`, stored in this order: at `ge1`
      by LLDP with the name `alpha` and by CDP with `mu`, at `ge2` by LLDP with `beta` and by CDP
      with `kappa`, and at `ge3` by CDP with `beta`, when the topology is derived, then it lists
      the two placeholders `address:198.51.100.11` and `name:beta`, and the link at A `ge3` ends
      at `address:198.51.100.11` (question 3 of ticket 01, answer a). The test
      `a_placeholder_whose_every_identifier_is_taken_joins_the_first_that_holds_its_first`
      decides it, and fails before the change.
- [ ] Given the two reports of criterion 1, and a third from A at `ge3` by CDP with
      `198.51.100.7` and the name `beta`, when the topology is derived, then it lists the
      two placeholders of criterion 1, and the link at A `ge3` ends at `name:beta`. The
      test `a_name_finds_its_placeholder_whichever_protocol_reported_it` decides it, and
      fails before the change.
- [ ] Given a report from A at `ge1` of a neighbour with the address `198.51.100.12`
      alone, one at `ge2` with `198.51.100.13` alone, and one at `ge3` that announces
      `198.51.100.13` and then `198.51.100.12`, when the topology is derived, then it
      lists the two placeholders `address:198.51.100.12` and `address:198.51.100.13`,
      and the link at A `ge3` ends at `address:198.51.100.12`, the one founded first.
      The test
      `a_neighbour_whose_two_addresses_name_two_placeholders_joins_the_one_founded_first`
      decides it, and fails before the change.
- [ ] Given a report from A at `ge1` of a neighbour that announces the address `198.51.100.9`
      and then `198.51.100.10`, and no chassis ID and no name, when the topology is derived,
      then it lists one placeholder, `address:198.51.100.10`, holding both addresses, and the
      link at A `ge1` ends at it. The test
      `a_placeholder_with_two_addresses_takes_the_one_that_sorts_first_as_text` decides it,
      and fails before the change.
- [ ] Given a report from A at `ge1` of a neighbour with the address `198.51.100.14` alone,
      one at `ge2` with the chassis ID `chassis-v` alone, one at `ge3` with the name `nu`
      alone, and one at `ge4` with `chassis-v`, `198.51.100.14`, and `nu`, when the topology
      is derived, then it lists the three placeholders `address:198.51.100.14`,
      `chassis-id:chassis-v`, and `name:nu`, and the link at A `ge4` ends at
      `chassis-id:chassis-v`, not at the placeholder founded first. The test
      `a_chassis_id_that_names_one_placeholder_wins_over_an_address_that_names_another`
      decides it. It passes before the change and pins what must stay.
- [ ] Given each new test, when `git grep -n -B2 <name> crates/mod-topology/tests/links.rs` runs,
      then the line `// Verifies: API-devices-merge-by-identifier-strength G-8 Q-3` stands above
      it, as above the tests of clause 21; and `git grep -c -F <name>
      docs/adr/API-devices-merge-by-identifier-strength.md` counts 1 for each, as ticket 01 wrote.
- [ ] Given the change, when `git diff origin/main...HEAD -- crates/mod-topology/tests/
      crates/app/tests/ | grep -c '^-[^-]'` runs, then it counts 0: no existing test changes,
      among them those of the links whose names begin with `t3_`, `t4_`, `r4_`, and
      `two_neighbours_announcing_`, and those of ends set by hand.
- [ ] Given the change, when `git grep -n "API-devices-merge-by-identifier-strength §22"
      crates/mod-topology/src/lib.rs crates/core-model/src/topology.rs docs/ARCHITECTURE.md`
      runs, then it finds at least one line in each.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/adapter-sqlite/ crates/adapter-rest/ crates/core-model/src/credential.rs` runs, then
      it shows nothing.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then they pass.

## Read first

- Touches: `crates/mod-topology/src/lib.rs` (the module doc, `placeholder`, `Built::add`, and where
  the topology's lists are written), `crates/mod-topology/tests/links.rs`,
  `crates/core-model/src/topology.rs` (the doc of `Placeholder`), `docs/ARCHITECTURE.md` (the
  entry of `mod-topology`).
- `docs/adr/API-devices-merge-by-identifier-strength.md`, clauses 3, 7, 8, 21, and 22 and the
  *Enforcement*; `docs/adr/ARC-hand-set-links-are-corrections.md`, clause 4.
- The spec `docs/plan/neighbours-meet-their-device/spec.md`, its *Existing behaviour* and
  *Implementation decisions*.
- The device lookup it copies: `Lookup` in `crates/core-model/src/device.rs`, and `strength` in
  `crates/core-model/src/kinds.rs`.
- Glossary: identifier, placeholder, link, shared port, evidence.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated", "A test builds its payloads
  from the generated types", "A rule about a device holds for the device, not for one report of
  it".
- The golden path:
  `two_neighbours_announcing_one_management_address_that_names_no_device_are_two_placeholders`
  of `links.rs`, with its helpers `announcing` and `placeholder_ids`, and `by_cdp` for a CDP
  report.
- The seam: the topology's `Deriver`, through `links.rs`.

## Blocked by

- docs/plan/neighbours-meet-their-device/01-the-clause-on-how-a-report-finds-its-placeholder.md
- docs/plan/neighbours-meet-their-device/02-a-report-with-no-identifier-keeps-its-port.md

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1, and
DEV-agent-harness-of-three §11, each answered:

- A test decides criteria 1 to 13, a search criteria 14 to 17, and the checks criterion 18.
- The scope is the placeholders of `mod-topology` and one doc of `core-model`. No schema, store,
  adapter, or port changes. A wrong result costs one revert. It waits for ticket 01, since it
  implements the clause that ticket 01 submits and the maintainer reads first
  (NUC-decisions-are-proposed-then-accepted §3). It waits for ticket 02, since both touch
  `Built::add` in `crates/mod-topology/src/lib.rs`, `crates/mod-topology/tests/links.rs`, and the
  entry of `mod-topology` in `docs/ARCHITECTURE.md`.
- It changes no ADR, proposed or accepted, and not the specification: clause 22 and the names of
  its tests stand already, by ticket 01. So it keeps nothing from the maintainer that
  DEV-agent-harness-of-three §1 keeps with the maintainer. It stores, encrypts, decrypts,
  assigns, and hands out no credential (DEV-agent-harness-of-three §11). It counts as one ticket
  under the cap of three (DEV-agent-harness-of-three §9).
- A wrong result shows as a placeholder split or joined against the clause, a link at another
  end, or a port marked shared, which the new tests and the existing tests of the links, the
  topology in `app`, and the REST lists catch. The revert of the merge undoes it. Criteria 1 to
  3, seen to fail before the change, prove it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - clause 22 is not in the ADR on `main`, or it states another rule than *What to build*;
  - a test needs another name than criterion 14 and ticket 01 fixed, or the ADR has to change;
  - an existing test of the links, of the topology in `app`, or of the REST lists has to change an
    assertion, those of ends set by hand included;
  - a placeholder would need an id with a suffix, or an id that is none of its identifiers;
  - `nuc gate` is still red after three attempts at one cause.
