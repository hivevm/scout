# Ticket: A report with no identifier keeps its reporter's port

<!-- Cut from docs/plan/neighbours-meet-their-device/spec.md on 2026-12-26. Made from the backlog
     entry "A dropped neighbour report takes its reporter's port out", under docs/backlog/ by the
     slug of that title, which the commit that files this ticket deletes. The maintainer answered
     Q2 (a) of step 2.1 on 2026-12-26. Step 2.1 corrected the entry: that such a device counts as
     not reporting has no observable effect, so only the ports are wrong. Every value here is a
     documentation value. -->

## What to build

Each report that names its neighbour by anything names its reporter's port, which the ports of
the topology then list, with its description, also where the neighbour is left with no
identifier. Such a report counts as no neighbour of that port, so it alone makes no port shared.
It still gives no link and no placeholder (clause 21 of the proposed
API-devices-merge-by-identifier-strength).

- `Built::add` in `crates/mod-topology/src/lib.rs` records the reporter's port, with its
  description, before it drops a report whose neighbour is left with no identifier. Such a report
  adds no neighbour to the port.
- That covers a report whose every identifier names no device. A report that names no
  neighbour at all, without a chassis ID, an address, or a name, stays dropped with its
  port, and so does the one entry of an empty list.
- Whether the reporter counts as reporting is not observed by any link (step 2.1). The session may
  leave `reporting` as it is. Criterion 4 pins what must stay.
- The module doc of `mod-topology` and the entry of `mod-topology` in `docs/ARCHITECTURE.md` say
  that such a report still names its reporter's port.

Ticket 01 asks the maintainer whether clause 21 shall state the port as well. This ticket does not
wait for it: Q2 (a) changes no clause, and the tests of this ticket cite the ADR as the test of
clause 21 beside them does, whichever the answer. On a yes, ticket 01 names these tests under
clause 21 by the names fixed here. No session of this ticket changes an ADR.

## Acceptance criteria

- [ ] Given a device A whose interface `ge2` carries the description `to the lab`, and a report
      from A at `ge2` of a neighbour known only by the management address `fe80::2`, when the
      topology is derived, then its ports list A `ge2`, not shared, with the description
      `to the lab`, and it lists no link and no placeholder. The test
      `a_neighbour_with_no_identifier_keeps_its_reporters_port_listed` of
      `crates/mod-topology/tests/links.rs` decides it, and fails before the change.
- [ ] Given a report with a local port and no chassis ID, no address, and no name, as the
      test builds it, when the topology is derived, then the topology is empty, its ports
      included. The test `a_report_that_names_no_neighbour_is_dropped` pins it and stays unchanged.
- [ ] Given a report from A at `ge1` of the device B and one at `ge1` of a neighbour known only by
      `fe80::1`, when the topology is derived, then the port A `ge1` is listed and not shared, and
      the one link at A `ge1` ends at B. The test
      `a_neighbour_with_no_identifier_makes_no_port_shared` decides it. It passes
      before the change and pins what must stay.
- [ ] Given a report from B of A at B's `ge1`, and a report from A at its `ge1` of a neighbour known
      only by `fe80::1`, when the topology is derived, then the link of B and A is one-sided. The
      test `a_neighbour_with_no_identifier_neither_confirms_nor_contradicts_a_link` decides it. It
      passes before the change and pins what must stay.
- [ ] Given each new test, when `git grep -n -B2 <name> crates/mod-topology/tests/links.rs` runs,
      then the line `// Verifies: API-devices-merge-by-identifier-strength G-8 Q-3` stands above
      it, as above
      `a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder`.
- [ ] Given the change, when `git diff origin/main...HEAD -- crates/mod-topology/tests/links.rs |
      grep -c '^-[^-]'` runs, then it counts 0: no existing test of the links changes, among them
      `a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder` and
      `t6_several_neighbours_behind_one_port_are_each_recorded_and_the_port_is_shared`.
- [ ] Given the change, when `git grep -n "still names its reporter's port" docs/ARCHITECTURE.md
      crates/mod-topology/src/lib.rs` runs, then it finds one line in each.
- [ ] Given the change, when `git diff --stat origin/main...HEAD -- docs/adr/ docs/SPECIFICATION.md
      crates/adapter-sqlite/ crates/core-model/src/credential.rs` runs, then it shows nothing.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `crates/mod-topology/src/lib.rs` (the module doc, `Built::add`, `Built::port`),
  `crates/mod-topology/tests/links.rs`, `docs/ARCHITECTURE.md` (the entry of `mod-topology`).
- The spec `docs/plan/neighbours-meet-their-device/spec.md`, its *Existing behaviour* and the
  first bullet of *Implementation decisions*.
- `docs/adr/API-devices-merge-by-identifier-strength.md`, clause 21 and its *Enforcement*.
- `Port` in `crates/core-model/src/topology.rs`, which needs no change.
- Glossary: identifier, placeholder, link, shared port.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated", "A test builds its payloads
  from the generated types".
- The golden path: `a_neighbour_known_only_by_what_names_no_device_gives_no_link_and_no_placeholder`
  and `t6_several_neighbours_behind_one_port_are_each_recorded_and_the_port_is_shared` of
  `links.rs`, and the helper `announcing` there.
- The seam: the topology's `Deriver`, through `links.rs`.

## Blocked by

- None (can start immediately)

## Mode

unattended. The conditions of NUC-large-work-is-planned §10, DEV-agent-harness-of-three §1, and
DEV-agent-harness-of-three §11, each answered:

- A test decides criteria 1 to 4, a search criteria 5 to 8, and the checks criterion 9.
- The scope is one function of `mod-topology`, its tests, and two sentences of docs. No schema,
  store, adapter, or port changes. A wrong result costs one revert. It shares no path with ticket
  01, which touches only the ADR, so the two run side by side. It is not blocked by ticket 01 for
  the reason that *What to build* gives.
- It changes no ADR, proposed or accepted, and not the specification, so it keeps nothing from
  the maintainer that DEV-agent-harness-of-three §1 keeps with the maintainer. It stores,
  encrypts, decrypts, assigns, and hands out no credential (DEV-agent-harness-of-three §11). It
  counts as one ticket under the cap of three (DEV-agent-harness-of-three §9), beside ticket 01.
- A wrong result shows as a port missing, a port marked shared, or a link whose state changes,
  which the new tests and the existing tests of the links, the topology in `app`, and the REST
  lists catch. The revert of the merge undoes it. Criterion 1, seen to fail before the change,
  proves it right.
- Stop: the session writes what it found into this ticket and hands off in any of these cases:
  - a criterion needs an ADR, the specification, or a schema changed;
  - an existing test of the links, of the topology in `app`, or of the REST lists has to change
    an assertion;
  - criterion 4 fails, so that the reporting of such a device turns out to be observable;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
