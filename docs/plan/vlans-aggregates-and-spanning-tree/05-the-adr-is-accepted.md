# Ticket: API-bridge-and-resolution-entries is accepted

<!-- Cut from docs/plan/vlans-aggregates-and-spanning-tree/spec.md on 2026-12-30. The acceptance of
     the plan's ADR is a ticket of its own, as in the plan of subject-data-lifetime, so that no
     branch that lands the work of ticket 01 deletes the only file that holds it. Every value here
     is a documentation value. -->

## What to build

The maintainer accepts API-bridge-and-resolution-entries by section 5 of the skill
`propose-adr`, after ticket 01 has landed the tests that first cite it:

- the ADR flips to accepted, and API-forwarding-and-resolution-entries flips to superseded by it,
  in their header lines and their index rows;
- the citations of the superseded ADR move to the successor by a map. Each clause keeps its
  number, so the map is the one line `API-forwarding-and-resolution-entries
  API-bridge-and-resolution-entries`;
- the specification cites the old ADR nowhere today. A citation of it there that has come since
  goes to the maintainer, who moves it in the same acceptance.

## Acceptance criteria

- [ ] Given the maintainer's yes, recorded in the hand-off, when the acceptance commit lands,
      then it comes after the commits of ticket 01 whose tests first cite the ADR. It flips the
      ADR to accepted, and API-forwarding-and-resolution-entries to superseded by it.
- [ ] Given the map under `.scratch/`, when `nuc remap --check` and then `nuc remap` apply it by
      section 5 of the skill `propose-adr`, then no file under `docs/adr/` changes but the two
      header lines and the index, and each citation of the old ADR outside `docs/adr/` names the
      successor.
- [ ] Given each changed file, when the loop of step 4 of that section compares it with the base,
      then no `Verifies:` marker names fewer identifiers than at the base.
- [ ] Given each citation of the old ADR in `docs/SPECIFICATION.md`, when the session hands off,
      then the hand-off names it for the maintainer.
- [ ] Given the change, `nuc check` reports no `inactive` citation, and `nuc gate` passes.

## Read first

- Touches: `docs/adr/API-bridge-and-resolution-entries.md`,
  `docs/adr/API-forwarding-and-resolution-entries.md`, `docs/adr/README.md`, and every file outside
  `docs/adr/` that cites the superseded ADR.
- `.agents/skills/propose-adr/SKILL.md`, section 5.
- `docs/adr/API-bridge-and-resolution-entries.md`: *Context*, the paragraph on what it carries,
  and *Enforcement*, its first bullet.
- The golden path: the commit that accepted API-neighbours-end-at-their-endpoint, aa0b9cb0.

## Blocked by

- docs/plan/vlans-aggregates-and-spanning-tree/01-the-vlans-of-a-device-are-listed.md

## Mode

with the human. Only the maintainer accepts an ADR
([NUC-decisions-are-proposed-then-accepted §5](../../adr/NUC-decisions-are-proposed-then-accepted.md)),
and only a human lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)). Stop: without the
maintainer's yes, the session releases its claim, and the ticket stays open.
