# Ticket: A shared port is one with two neighbours the system tells apart

<!-- Filed on 2026-12-26 by the second design revision of that day, the revision of the spec
     neighbours-meet-their-device, without a spec. Survey candidate with evidence: review round 1
     of ticket 02 of that spec (PR 102), lesser finding 4, which its hand-off and that of ticket
     01 (PR 103, "Left to the design revision") handed on. The convention "A rule changes
     everywhere it is stated" covers it. The two comments of `crates/simulator/` came with review
     round 1 of the revision; they misuse a glossary term (NUC-documents-are-fixed §5). -->

## What to build

The topology marks a port shared where the reports at it name more than one neighbour that it
tells apart: more than one device or placeholder (`p.port.shared = p.neighbours.len() > 1` in
`crates/mod-topology/src/lib.rs`). Since ticket 02 of neighbours-meet-their-device, a report
whose neighbour is left with no identifier names its reporter's port and adds no neighbour to it.
Since ticket 03, one neighbour reported by LLDP with its chassis ID and by CDP without it is one
placeholder. So a port at which two neighbours were reported is not always shared.

Two texts still define a shared port by the reports:

- the glossary entry **Shared port** in `docs/GLOSSARY.md`: "a port of a device at which more
  than one neighbour was reported";
- the doc of `Port::shared` in `crates/core-model/src/topology.rs`: "more than one neighbour was
  reported at it".

The session rewrites both to say what the code decides: more than one neighbour that the system
tells apart, a device or a placeholder, sits behind the port. The glossary entry keeps its example
of an unmanaged switch and its form (NUC-documents-are-fixed §5). The doc of `Port::shared` cites
the clauses that decide which reports name a neighbour:
API-devices-merge-by-identifier-strength §21 and API-devices-merge-by-identifier-strength §22.

Two module comments of `crates/simulator/` call the one UDP port of the simulated devices a
shared port: "the one shared port" in `src/main.rs` and "the shared port" in
`tests/binary.rs`. The session rewrites both to "the one UDP port they all use", as the
overview reads since the revision. No code changes, and no test changes but that comment.

## Acceptance criteria

- [ ] Given the tree after the change, when `git grep -n "neighbour was reported"` runs over
  `docs/GLOSSARY.md` and `crates/`, then it finds no line.
- [ ] Given the tree after the change, when `tr -s '\n ' ' ' < docs/GLOSSARY.md` reads its line
  breaks and indents as one space, then `grep -c -F` of this sentence in its output prints `1`:
  "**Shared port** — a port of a device behind which more than one neighbour sits that the system
  tells apart, each a device or a placeholder, such as one that leads to an unmanaged switch."
- [ ] Given the tree after the change, when the doc of `Port::shared` is read, then it says the
  same and cites API-devices-merge-by-identifier-strength §21 and
  API-devices-merge-by-identifier-strength §22.
- [ ] Given the tree after the change, when `git grep -n -i "shared port" -- crates/simulator`
  runs, then it finds no line.
- [ ] Given the diff of the branch against its base, when `git diff --stat` runs, then it lists
  `docs/GLOSSARY.md`, `crates/core-model/src/topology.rs`, `crates/simulator/src/main.rs`,
  `crates/simulator/tests/binary.rs`, and the deletion of this file, and nothing else.
- [ ] Given the existing tests `a_neighbour_with_no_identifier_makes_no_port_shared` and
  `one_neighbour_reported_by_lldp_and_by_cdp_is_one_placeholder_in_either_order` of
  `crates/mod-topology/tests/links.rs`, when `nuc gate` runs, then both pass unchanged, and
  `nuc check` and `nuc gate` pass.

## Read first

- Touches: `docs/GLOSSARY.md`, `crates/core-model/src/topology.rs`,
  `crates/simulator/src/main.rs`, `crates/simulator/tests/binary.rs`.
- `Built::port` and `finish` in `crates/mod-topology/src/lib.rs`, where `shared` is set. Read
  only; it does not change.
- Clauses 21 and 22 of the proposed API-devices-merge-by-identifier-strength, by
  `nuc sense binding-adrs --sections --path crates/core-model/src/topology.rs`.
- `docs/CONVENTIONS.md`: "A rule changes everywhere it is stated". `git grep -n -i "shared"`
  over `docs/` and `crates/` finds the other texts.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- No behaviour changes, so a search or a reading of the diff decides criteria 1 to 5. The
  existing tests and the checks decide criterion 6.
- The scope is four texts in four files. A wrong result costs one revert.
- It touches nothing DEV-agent-harness-of-three keeps with the maintainer. It changes no ADR,
  proposed or accepted, its status, or `docs/SPECIFICATION.md` (DEV-agent-harness-of-three §1).
  `crates/core-model/src/topology.rs` holds no credential code. In the two files of
  `crates/simulator/` the session changes the module comment only, so it touches no code that
  stores, encrypts, decrypts, assigns, or hands out credentials
  (DEV-agent-harness-of-three §11). It counts as one ticket under the cap of three
  (DEV-agent-harness-of-three §9). It shares no path with ticket 04 of this directory, so both
  may run at once.
- A wrong result shows in the review as a definition that differs from what `finish` decides.
  The revert undoes it. The two existing tests of criterion 6 prove the behaviour the text states.
- Stop: the session writes what it found here and hands off where the definition would need a
  word the glossary lacks, where a path other than the four touched would have to change, where an
  ADR, proposed or accepted, or the specification would have to change, or where the checks stay
  red after three attempts.
