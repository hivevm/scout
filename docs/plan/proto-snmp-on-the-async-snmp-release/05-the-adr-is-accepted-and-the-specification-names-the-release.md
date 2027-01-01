# Ticket: The ADR is accepted, and the specification names the release

<!-- Cut from docs/plan/proto-snmp-on-the-async-snmp-release/spec.md on 2027-01-01. It joins two
     acts of the maintainer that one review decides: the specification change of decision 7 names
     API-snmp-through-proto-snmp, whose basis it moves, and NUC-documents-are-fixed §2 has the
     human supersede such an ADR in the same review. It comes after the real device and the load
     test, and the tests of tickets 06 and 07, so that the maintainer accepts with their results
     in hand; the maintainer confirmed the order after the real device and the load test on
     2027-01-01 (decision 13 of the answers to the plan's review). -->

## What to build

The maintainer accepts `API-proto-snmp-on-the-release` by section 5 of the skill
`propose-adr`, and lands the reworded assumption of the specification in the same change:

- the new ADR flips to accepted, and API-snmp-through-proto-snmp to superseded by it, in their
  header lines and their index rows;
- the citations of the old ADR outside `docs/adr/` move to the successor by a map under
  `.scratch/`, clause by clause as the successor's *Context* or ticket 01's hand-off, commit
  7f3b769d, maps them;
- the assumption on reused crates in `docs/SPECIFICATION.md` is reworded, as this draft proposes
  and the maintainer lands (decision 7):

  > - The SNMP part builds on the release of async-snmp from crates.io.

  in place of

  > - The SNMP part depends on a locally changed async-snmp (DES padding).

  The commit of the change names API-snmp-through-proto-snmp, whose basis it moves, and its
  successor.

Where ticket 03, 04, or 06 found a difference that bears on the ADR, the maintainer decides first
whether the ADR takes a revision before the acceptance; the session does not accept around it.
A finding after the acceptance needs a further ADR, not a revision (decision 13).

## Acceptance criteria

- [ ] Given the maintainer's yes, recorded in the hand-off, when the acceptance commit lands,
      then it flips the new ADR to accepted and API-snmp-through-proto-snmp to superseded by it,
      and `git diff <base>...HEAD -- docs/adr/` changes only those two header lines and their
      index rows.
- [ ] Given the map applied by section 5 of `propose-adr`, when `nuc check` runs, then it passes
      with no `docs/adr-refs` failure, and the comparison loop of that section prints no file
      whose markers name fewer identifiers than at `<base>`.
- [ ] Given `docs/SPECIFICATION.md`, when `git diff <base>...HEAD -- docs/SPECIFICATION.md` runs,
      then it changes the one line of the assumption alone, the maintainer landed it, and the
      commit message names API-snmp-through-proto-snmp and its successor.
- [ ] Given the change, when `nuc gate` runs, then it passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/adr/API-proto-snmp-on-the-release.md`,
  `docs/adr/API-snmp-through-proto-snmp.md`, `docs/adr/README.md`, `docs/SPECIFICATION.md`
  (*Assumptions*, reused crates), and every file outside `docs/adr/` that cites the old ADR,
  which `git grep -l API-snmp-through-proto-snmp` lists.
- `.agents/skills/propose-adr/SKILL.md`, section 5; `nuc remap`.
- The hand-offs of tickets 03, 04, and 06, for what the real device, the load test, and the test
  of the stricter decoding found.
- The golden path: ticket 03 of subject-data-lifetime, the acceptance of
  API-subject-data-ends-after-absence.

## Blocked by

- docs/plan/proto-snmp-on-the-async-snmp-release/03-the-zyxel-gives-its-lists-after-the-switch.md
- docs/plan/proto-snmp-on-the-async-snmp-release/04-the-load-test-holds-q-5-after-the-switch.md
- docs/plan/proto-snmp-on-the-async-snmp-release/06-the-tests-pin-the-decoding-of-the-release.md
- docs/plan/proto-snmp-on-the-async-snmp-release/07-the-lock-file-holds-the-one-async-snmp.md

## Mode

with the human. Only the maintainer changes the status of an ADR
([NUC-decisions-are-proposed-then-accepted §5](../../adr/NUC-decisions-are-proposed-then-accepted.md))
and lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)). Stop: without the
maintainer's yes, the session releases its claim, and the ticket stays open.
