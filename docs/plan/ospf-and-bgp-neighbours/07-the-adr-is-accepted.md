# Ticket: API-routing-neighbours is accepted

<!-- Cut from docs/plan/ospf-and-bgp-neighbours/spec.md on 2027-01-01. The acceptance of the plan's
     ADR is a ticket of its own, so that no branch that lands the work of another ticket deletes the
     only file that holds it. It comes after the tests that cite every clause and after the lab
     router, so that the maintainer accepts with the real router's result in hand, and a finding of
     ticket 08 is still a revision of the proposed ADR. -->

## What to build

The maintainer accepts API-routing-neighbours by section 5 of the skill `propose-adr`:

- the ADR flips to accepted in its header line and its index row;
- it supersedes nothing, so no citation moves;
- where ticket 08 or a review found a difference that bears on a clause, the maintainer decides
  first whether the ADR takes a revision before the acceptance. The session does not accept around
  it.

## Acceptance criteria

- [ ] Given the maintainer's yes, recorded in the hand-off, when the acceptance commit lands, then
      `git diff <base>...HEAD -- docs/adr/` changes only the header line of the ADR and its index
      row.
- [ ] Given `git grep -l 'Verifies:.*API-routing-neighbours'`, when the session hands off, then
      the hand-off names a test for each clause that *Enforcement* names a test for.
- [ ] Given the change, `nuc check` passes, and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/adr/API-routing-neighbours.md`, `docs/adr/README.md`.
- `.agents/skills/propose-adr/SKILL.md`, section 5.
- `docs/adr/API-routing-neighbours.md`: *Enforcement*.
- The hand-off of ticket 08, for what the lab router and the Zyxel gave.
- The golden path: the acceptance of API-bridge-and-resolution-entries, 4ba4e39f.

## Blocked by

- docs/plan/ospf-and-bgp-neighbours/02-the-routing-neighbours-are-listed-with-the-device.md
- docs/plan/ospf-and-bgp-neighbours/05-a-run-queries-a-routing-neighbour-s-address.md
- docs/plan/ospf-and-bgp-neighbours/08-a-lab-router-confirms-the-readings.md
- docs/plan/ospf-and-bgp-neighbours/11-the-routing-readings-are-fuzzed-and-their-cost-counted.md

## Mode

with the human. Only the maintainer changes the status of an ADR
(NUC-decisions-are-proposed-then-accepted §5). Stop: without the maintainer's yes, the session
releases its claim, and the ticket stays open.
