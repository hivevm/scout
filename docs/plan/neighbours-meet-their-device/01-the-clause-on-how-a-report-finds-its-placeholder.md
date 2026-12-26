# Ticket: The clause on how a report finds its placeholder

<!-- Cut from docs/plan/neighbours-meet-their-device/spec.md on 2026-12-26, by the maintainer's
     answer Q5 a of step 2.1. It holds the rule of Q3 a (the backlog entry of two neighbours that
     share only a weak identifier) and of Q4 a (finding F1 of step 2.1). The entry itself is
     deleted by the commit that files ticket 03, which implements it. Every value here is a
     documentation value. -->

## What to build

The proposed API-devices-merge-by-identifier-strength gets a clause that decides how a report of a
neighbour that no device holds finds its placeholder, and how a placeholder is named. The session
drafts it, submits it in a commit of ADRs only, and stops for the maintainer's reading
(NUC-decisions-are-proposed-then-accepted §3). Ticket 03 implements it afterwards, unattended,
and changes no ADR. So the clause's *Enforcement* names the tests of ticket 03 now, by the names
ticket 03 fixes.

The clause is the placeholder counterpart of clause 8, appended as clause 22 under a heading of
its own after clause 21, so that no clause number the tests or the docs cite moves. It states the
rule of the spec's *Implementation decisions*, "How a report finds its placeholder":

- A report of a neighbour that no device holds must find its placeholder by its strongest
  identifier that names exactly one placeholder, unless the two contradict. Where several of its
  identifiers of one strength each name exactly one placeholder, and not the same one, the report
  finds none so.
- In this clause, a report and a placeholder contradict where both hold values of one strong or
  medium kind and share none of them.
- A report and a placeholder that share a chassis ID do not contradict, whatever their names.
- Where no such kind decides, they contradict where both hold names reported by one protocol and
  share none of them. `mod-topology` must not read names of two protocols as a contradiction. A
  name must name each placeholder that holds it, whichever protocol reported it.
- A report that finds no placeholder so, and whose identifiers name several placeholders,
  joins the one founded first of those it does not contradict. A report that contradicts
  each of them founds one.
- A report that finds no placeholder must found one.
- A placeholder's identifier must be the kind and the value of one of its identifiers.
  `mod-topology` must write it once all reports are read, to the placeholders in the order
  they were founded. Each takes the first of its identifiers that no earlier placeholder
  took: a chassis ID, then an address, then a name, and within one kind the value that
  sorts first as text.
- A placeholder each of whose identifiers an earlier placeholder took must not stay. Its
  reports must join the placeholder founded first that holds its first identifier of that
  order.
- No identifier of a placeholder may take a suffix.
- A placeholder found by a weak identifier is a lookup, not a merge of two devices, so clause 8
  does not forbid it (the maintainer's reading of G-5 under Q4 a).

The session adds to *Applies to* "the placeholders of `crates/mod-topology/` and `Placeholder` of
`crates/core-model/`". It adds a bullet for clause 22 under *Enforcement*, after the one of
clause 21, that names these tests of `crates/mod-topology/tests/links.rs` (ticket 03):

- `two_neighbours_at_one_address_with_two_names_by_one_protocol_are_two_placeholders`;
- `the_second_neighbour_at_a_shared_address_is_the_placeholder_of_its_name`;
- `one_neighbour_reported_by_lldp_and_by_cdp_is_one_placeholder_in_either_order`;
- `names_announced_by_two_protocols_tell_no_two_placeholders_apart`;
- `a_neighbour_whose_address_names_two_placeholders_joins_the_one_founded_first`;
- `two_neighbours_with_two_chassis_ids_at_one_address_stay_two_placeholders`;
- `three_neighbours_at_one_address_with_three_names_are_three_placeholders`;
- `two_reports_that_share_a_chassis_id_are_one_placeholder_whatever_their_names`;
- `a_placeholder_whose_every_identifier_is_taken_joins_the_first_that_holds_its_first`;
- `a_name_finds_its_placeholder_whichever_protocol_reported_it`;
- `a_neighbour_whose_two_addresses_name_two_placeholders_joins_the_one_founded_first`.

### The questions for the maintainer

The session puts these with the clause's commit, and the maintainer answers them in the reading:

1. **A report whose identifiers name several placeholders, and none exactly one that it does not
   contradict, or two by two identifiers of one strength.** Example: the placeholders
   `address:198.51.100.7` (name `alpha`) and `name:beta` (also at `198.51.100.7`), and a report
   that announces `198.51.100.7` alone, or with the name `gamma`. A second example: the
   placeholders `address:198.51.100.12` and `address:198.51.100.13`, and a report that announces
   both addresses.
   - (a) It joins the placeholder founded first of those it names and does not contradict, as
     clause 7 has a sighting join the first device of its order. A report that contradicts each
     of them, as the one named `gamma` does, founds one.
   - (b) It founds a placeholder of its own. Each of its identifiers is then taken, so it is the
     placeholder of question 3.
   - **Recommended: (a).** Ticket 03 states (a) as its criteria 5, 6, and 11, and the clause
     states it with the phrase "joins the one founded first". On another answer, the session
     rewords those criteria and the names of their tests in ticket 03, and the names under
     *Enforcement*, in one commit of the plan beside the ADR's.
2. **The port of clause 21 (Q2 a).** Shall clause 21 also state that a report whose neighbour is
   left with no identifier still names its reporter's port, and counts as no neighbour of it?
   - (a) No. Clause 21 says "no link and no placeholder", which says nothing about the port, and
     the architecture overview states the rule (ticket 02).
   - (b) Yes, as a bullet of clause 21 after "A neighbour left with no identifier must give no link
     and no placeholder". *Enforcement* of clause 21 then names the three tests of ticket 02:
     `a_neighbour_with_no_identifier_keeps_its_reporters_port_listed`,
     `a_neighbour_with_no_identifier_makes_no_port_shared`, and
     `a_neighbour_with_no_identifier_neither_confirms_nor_contradicts_a_link`.
   - **Recommended: (a),** as step 2.1 recommended under Q2. Either answer leaves ticket 02 as it
     is, since its tests cite this ADR as the test of clause 21 beside them does.
3. **A placeholder each of whose identifiers an earlier placeholder took.**
   - (a) Its reports join the placeholder founded first that holds its first identifier,
     as every such report does today.
   - (b) It takes a suffix, which breaks ARC-hand-set-links-are-corrections §4.
   - **Recommended: (a).** On (b), the session stops, since the spec and ticket 03 then change
     first. The case needs no second protocol. The placeholders of `198.51.100.13` and of
     `198.51.100.12`, founded in that order, and a report that announces both addresses give
     it: the first then takes `address:198.51.100.12`. Ticket 03 pins the answer with one test.

The session also names to the maintainer what the spec leaves out: a link set by hand whose end
names a placeholder by an identifier other than its id stays as named, as today
(ARC-hand-set-links-are-corrections §4). Under the clause, a neighbour reported by CDP alone and
by LLDP with its chassis ID is listed as the placeholder of its chassis ID, no longer of its
address. Two neighbours at one address swap their ids where a later run stores their reports in
the other order (ticket 03, criterion 2), since the ids follow the order founded. So a later run
may rename both. A neighbour without a chassis ID that announces several addresses is named by
the address that sorts first as text, no longer by the one reported first: `198.51.100.10` sorts
before `198.51.100.9`.

## Acceptance criteria

- [ ] Given the change, when `git grep -n "^22\. "
      docs/adr/API-devices-merge-by-identifier-strength.md` runs, then it finds one line, in the
      *Decision*; and `git grep -n "^21\. An address that names no device"` on the same file still
      finds clause 21, so clauses 1 to 21 keep their numbers.
- [ ] Given the change, when `git grep -n -F "placeholders of \`crates/mod-topology/\`"
      docs/adr/API-devices-merge-by-identifier-strength.md` runs, then it finds the line
      *Applies to*.
- [ ] Given the change, when `git grep -c -F <name>
      docs/adr/API-devices-merge-by-identifier-strength.md` runs for each of the thirteen test
      names, the eleven of *What to build* and the two of criteria 12 and 13 of ticket 03, then
      each counts 1; on answer 2 (b), the same holds for the three names of ticket 02.
- [ ] Given the change, when `git grep -n -F "joins the one founded first"` runs on the ADR and on
      `docs/plan/neighbours-meet-their-device/03-a-report-finds-the-placeholder-it-stands-for.md`,
      then it finds the phrase in both, or the phrase that states the maintainer's other answer to
      question 1 stands in both.
- [ ] Given the change, when `git grep -n "Status:"
      docs/adr/API-devices-merge-by-identifier-strength.md` runs, then it shows `🟡 proposed`, as
      before.
- [ ] Given the branch, when `git show --stat --format= <commit>` runs on each commit that changes
      the ADR, then it lists `docs/adr/API-devices-merge-by-identifier-strength.md` alone; and
      `git diff --stat origin/main...HEAD -- docs/SPECIFICATION.md crates/` shows nothing.
- [ ] Given the branch, when `git diff --name-only origin/main...HEAD -- docs/adr/` runs, then it
      lists `docs/adr/API-devices-merge-by-identifier-strength.md` alone.
- [ ] Given the change, when `nuc sense plain-rules` runs, then it reports nothing on the added
      lines of the ADR; and `nuc check` and `nuc gate` pass.

## Read first

- Touches: `docs/adr/API-devices-merge-by-identifier-strength.md` (*Applies to*, clauses 7, 8,
  and 21 of the *Decision*, *Enforcement*); on another answer to question 1,
  `docs/plan/neighbours-meet-their-device/03-a-report-finds-the-placeholder-it-stands-for.md`.
- The spec `docs/plan/neighbours-meet-their-device/spec.md`, its *Implementation decisions* and
  *Out of scope*.
- `docs/adr/NUC-decisions-are-proposed-then-accepted.md`, clauses 2 to 4 and 6;
  `docs/adr/ARC-hand-set-links-are-corrections.md`, clause 4;
  `docs/adr/DEV-agent-harness-of-three.md`, clause 1.
- The code the clause describes: `placeholder` and `Built::add` in
  `crates/mod-topology/src/lib.rs`; `Lookup` and `strength` in `crates/core-model/src/`.
- [`AGENTS.md` §4](../../../AGENTS.md#4-working-style), "Write a rule plainly".
- Glossary: identifier, placeholder, sighting.
- The golden path: clause 21 and its *Enforcement* bullet, added the same way by ticket 01 of the
  spec neighbour-reports.

## Blocked by

- None (can start immediately)

## Mode

with the human, because the ticket's whole work is a clause of an ADR, and only the maintainer
decides an ADR (DEV-agent-harness-of-three §1). No session changes an ADR unattended, proposed or
accepted. The conditions of NUC-large-work-is-planned §10, each answered:

- A search decides each of criteria 1 to 7, and the checks criterion 8. That condition holds.
- The scope is one proposed ADR and, on another answer to question 1, one ticket file. A wrong
  result costs one revert. That condition holds.
- It touches what DEV-agent-harness-of-three §1 keeps with the maintainer, an ADR. That condition
  fails, so the ticket is not unattended. It stores, encrypts, decrypts, assigns, and hands out
  no credential, so DEV-agent-harness-of-three §11 does not apply. It counts as one ticket under
  the cap of three (DEV-agent-harness-of-three §9), beside ticket 02.
- A wrong result shows in the maintainer's reading, or as a test of ticket 03 that the clause
  does not describe, which that ticket's review reads. The revert of the ADR's commit undoes it.
  The maintainer's reading proves it right.
- Stop: the session commits the clause, with the questions in its hand-off, and stops before
  anything else, until the maintainer has read it. It stops again where the maintainer asks for
  another rule than the spec's, since the spec and ticket 03 then change first. It stops where
  the clause cannot be worded so that clauses 1 to 21 keep their numbers, where the status of an
  ADR or another ADR would change, or where the checks stay red after three attempts at one
  cause. Only the maintainer changes the status of the ADR.
