# Ticket: A superseding ADR for the links derived from forwarding tables

<!-- Filed on 2026-12-28 from the backlog entries
     an-entry-at-no-interface-of-its-reporter-is-no-doubt-for-the-link-of-two-switches and
     a-port-another-device-reports-as-its-far-port-is-no-uplink (group A of the triage), by the
     maintainer's triage of that day (point 6, Q5 (b)), without a spec. The reviews of tickets 03
     and 05 of endpoints-from-mac-and-arp-tables found them. The line numbers stand here as on
     c6b5a26. Every value here is a documentation value. -->

## What to build

ARC-links-derived-from-forwarding-tables is accepted. Two gaps of it, and two things ticket 05 of
endpoints-from-mac-and-arp-tables left beside it, need one ADR that supersedes it, and then the
code that follows:

- **An entry at no interface of its reporter is doubt for clause 7 too.** Clause 5 counts an entry
  at an `interface_index` that resolves to no interface of its reporter as doubt: the endpoint it
  names gets no link. Clause 7 reads "A learned at p", so such an entry puts the forwarding device
  it names at no port and in neither set of clause 7. It can make the cover fail, and it can make
  disjointness pass. The review of ticket 05 showed it: switch A at `192.0.2.1` learned B at its
  port 1 and C at an interface A does not have; B at `192.0.2.2` learned A and C at its port 2; C
  at `192.0.2.3` learned A and B at its port 1. The topology derives the link A1–B2. With the same
  entry of C at A's port 1, it derives no link, since the two sets then share C. So an entry that
  does not resolve turns "no link" into a link, against Q-3 (in doubt, no link). The dispatcher
  decided on 2026-12-28 (point 38 (3)) that such an entry counts as doubt for clause 7 as for clause
  5: a forwarding device named by it gets no link of clause 7. The maintainer's answer 11 (b) of
  2026-12-28 reads it as a bar of the entry's reporter: A or B gets no link of clause 7 while the
  entry stands.
- **Clause 6 names the switches of clause 7.** Clause 6 names only the devices clause 5 links. The
  code makes each switch of a link of clause 7 a neighbour of the other's port too, and point 38 (4)
  keeps that; clause 6 gains the sentence.
- **The *Enforcement* names the tests ticket 05 added.** It gains
  `a_facing_port_with_a_neighbour_report_gives_no_switch_link` (clauses 4, 7, 11),
  `a_link_set_by_hand_at_the_far_port_wins_over_a_switch_link` (clause 10),
  `a_report_between_two_switches_at_other_ports_drops_their_switch_link` (clause 11), and
  `a_switch_link_at_a_silent_switch_is_stale` (clause 1) (`crates/mod-topology/tests/forwarding.rs`,
  `:815`, `:889`, `:912`, `:939`). Ticket 08 of this triage leaves the names of the seven tests the
  *Enforcement* names that hold "derived link" in its narrow sense; the new ADR may restate them
  under new names, and the tests follow.
- **A port another device reports as its far port is an uplink.** Clause 4 makes a port an uplink
  where a neighbour report of the device itself is in force at it, or where the device learned
  another forwarding device there. A report of another device that names the port as its far port
  makes it no uplink. The review of ticket 03 showed it: switch B at `192.0.2.2` reports by LLDP
  switch A at `192.0.2.1`, at A's port `ge5`; A reports no neighbour and learned the endpoint E,
  `00:00:5e:00:53:01`, at `ge5`; the topology lists the one-sided link from B to A's `ge5` and,
  beside it, a link in the state derived from A's `ge5` to E. The ADR's title says the topology
  derives a link "only where no neighbour protocol reports at its ports". Clause 4 gains a third
  bullet: a port is an uplink where a report in force of another device names it as its far port
  and the port resolves.

The maintainer decided on 2026-12-28 (Q5 (b)) that one superseding ADR carries all four, and that
this ticket is worked with the maintainer in two phases:

1. **The ADR.** The session writes the superseding ADR through the skill `propose-adr`, as
   `proposed`, and hands it to the maintainer. The phase ends with the maintainer's yes, or with
   the maintainer's changes taken in and a yes.
2. **The code.** Once the maintainer accepted the ADR, the session makes the code and the tests
   follow it: `placed` and `joined` in `crates/mod-topology/src/forwarding.rs` (`:58`, `:111`,
   `:118`, `:153`, `:177`), and the far ports of the reports that `crates/mod-topology/src/lib.rs`
   builds and passes it (`reported_ports`, `:199`; `:126-131`). `docs/ARCHITECTURE.md` states the
   rule of the uplink and of the doubt (`:262-275`).

## Acceptance criteria

- [ ] Given the proposal, when the maintainer reads it, then one ADR under `docs/adr/` supersedes
  ARC-links-derived-from-forwarding-tables and carries the four parts above and the bar of clause
  7 that the maintainer's answer 11 (a) of 2026-12-28 adds, and `nuc check` passes on it.
- [ ] Given the maintainer's yes, when the record is read, then the new ADR is accepted and
  ARC-links-derived-from-forwarding-tables is superseded by it, as `docs/adr/README.md` says a
  supersession is written; no code changed before the yes.
- [ ] Given switches A, B, and C as in the first part, with C's entry at an interface A does not
  have, when the topology derives, then it lists no link of two switches; the test is seen to fail
  before the code changes.
- [ ] Given B's LLDP report of A at A's port `ge5`, and A's entry of E at `ge5`, when the topology
  derives, then it lists the one-sided link from B to A's `ge5`, and no link in the state derived
  from A's `ge5` to E; the test is seen to fail before the code changes.
- [ ] Given switch D's report in force of A at A's port p, A with no report, and A's p and B's q
  complementary as clause 7 reads them, when the topology derives, then it lists the one-sided
  link from D to A's p, and no link of two switches at p; the test is seen to fail before the code
  changes.
- [ ] Given a link of clause 7, when the topology derives, then each of its switches counts as a
  neighbour of the other's port, as a test the new ADR's *Enforcement* names holds; the code holds
  it already, so the test pins it and the hand-off says that it is not seen to fail first.
- [ ] Given the maintainer's yes, when `docs/GLOSSARY.md` is read, then *Link* names the link of
  forwarding entries, *Uplink* holds the third case of clause 4, and *Location* reads "where a link
  of forwarding entries places an endpoint" (answer 11 (c)).
- [ ] Given the existing tests of `crates/mod-topology/tests/`, `crates/app/tests/topology.rs`,
  `crates/app/tests/rest.rs`, and `crates/app/tests/run.rs` that cite
  ARC-links-derived-from-forwarding-tables, when they run, then each passes, citing the new ADR
  where it decides them; a test that changes has its reason in the hand-off.
- [ ] Given the change, when `git grep -n 'ARC-links-derived-from-forwarding-tables' --
  ':!docs/adr'` runs, then each line names the ADR only where a reader is sent to the superseded
  record on purpose.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass.

## Read first

- Touches: a new ADR under `docs/adr/`, the status of
  `docs/adr/ARC-links-derived-from-forwarding-tables.md`, and the index the README of `docs/adr/`
  names; `crates/mod-topology/src/forwarding.rs`; `crates/mod-topology/src/lib.rs`;
  `crates/mod-topology/tests/forwarding.rs`; the citations in `crates/app/tests/topology.rs`,
  `crates/app/tests/rest.rs`, and `crates/app/tests/run.rs`; `docs/ARCHITECTURE.md`, the paragraph
  of `mod-topology` on forwarding entries; `docs/GLOSSARY.md`, *Link*, *Uplink*, and *Location*
  (answer 11 (c)).
- Read first of all: ARC-links-derived-from-forwarding-tables whole, since this ticket supersedes
  it; the skill `propose-adr`; `docs/adr/README.md`, the mechanics of a supersession;
  ARC-hand-set-links-are-corrections §5; `docs/SPECIFICATION.md`, Q-3.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each.
- The glossary: *Link*, *Uplink*, *Location*, as ticket 08 of this triage leaves them.
- The golden path: the tests of clause 7 in `crates/mod-topology/tests/forwarding.rs`, among them
  `a_facing_port_with_a_neighbour_report_gives_no_switch_link` (`:815`).
- The seam: the derivation of `mod-topology`, fed with generated observations and devices by the
  helpers of `crates/mod-topology/tests/forwarding.rs`.

## Blocked by

- docs/plan/triage-2026-12-28/08-the-term-derived-link-takes-its-wide-sense.md
- docs/plan/triage-2026-12-28/09-a-recording-makes-up-values-in-the-class-its-readers-ask.md

## Mode

with the human. The ticket writes an ADR that supersedes an accepted one, and only the maintainer
decides an ADR (DEV-agent-harness-of-three §1), so NUC-large-work-is-planned §10 does not admit it
unattended. The maintainer works it with the session: the ADR through `propose-adr`, the
maintainer's yes, then the code. Tickets 08 and 09 change `docs/ARCHITECTURE.md`, and ticket 08
the comments and tests of `mod-topology`, so both come first. Stop: the session hands off after the
proposal until the maintainer answers; it hands off where the maintainer's answer changes the scope
beyond the four parts, where the code of the second phase would need a clause the accepted ADR
does not hold, or where the checks stay red after three attempts at one cause.
