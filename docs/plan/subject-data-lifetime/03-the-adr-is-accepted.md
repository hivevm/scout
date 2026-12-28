# Ticket: API-subject-data-ends-after-absence is accepted

<!-- Cut from docs/plan/subject-data-lifetime/spec.md on 2026-12-28, after the first review of the
     plan: the acceptance of the ADR is a ticket of its own, so that no branch that lands the work
     of ticket 01 deletes the only file that holds it. Every value here is a documentation
     value. -->

## What to build

The maintainer accepts API-subject-data-ends-after-absence by section 5 of the skill
`propose-adr`, after ticket 01 has landed the tests that first cite it:

- the ADR flips to accepted, and API-lists-in-force-by-order and API-derive-per-wave flip to
  superseded by it, in their header lines and their index rows;
- the citations of the two superseded ADRs move to the successor by a map;
- each citation of them in `docs/SPECIFICATION.md` goes to the maintainer, who moves it in the
  same acceptance.

## Acceptance criteria

- [ ] Given the maintainer's yes, recorded in the hand-off, when the acceptance commit lands,
      then it comes after the commits whose tests first cite the ADR. It flips the ADR to
      accepted, and API-lists-in-force-by-order and API-derive-per-wave to superseded by it.
- [ ] Given the citations of the two superseded ADRs, when the map under `.scratch/` is applied
      by section 5 of the skill `propose-adr`, then a clause of API-derive-per-wave keeps its
      number, a clause of API-lists-in-force-by-order takes its number plus 21, and no file
      under `docs/adr/` changes but the three header lines and the index.
- [ ] Given each citation of the two superseded ADRs in `docs/SPECIFICATION.md`, when the
      session hands off, then the hand-off names it for the maintainer.
- [ ] Given the change, `nuc gate` passes, and no `Verifies:` marker names fewer identifiers than
      at the base.

## Read first

- Touches: `docs/adr/API-subject-data-ends-after-absence.md`,
  `docs/adr/API-lists-in-force-by-order.md`, `docs/adr/API-derive-per-wave.md`,
  `docs/adr/README.md`, and every file outside `docs/adr/` that cites the two superseded ADRs.
- `.agents/skills/propose-adr/SKILL.md`, section 5, and the map script
  `.agents/skills/normalize/remap.sh`.
- `docs/adr/API-subject-data-ends-after-absence.md`: *Context*, the map of the old clauses to the
  new, and *Enforcement*, its last bullet.
- The golden path: the commit that accepted ARC-forwarding-links-only-beyond-doubt, 095bacd.

## Blocked by

- docs/plan/subject-data-lifetime/01-a-silent-switch-ends.md

## Mode

with the human. Only the maintainer accepts an ADR
([NUC-decisions-are-proposed-then-accepted §5](../../adr/NUC-decisions-are-proposed-then-accepted.md)),
and only a human lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)). Stop: without the
maintainer's yes, the session releases its claim, and the ticket stays open.
