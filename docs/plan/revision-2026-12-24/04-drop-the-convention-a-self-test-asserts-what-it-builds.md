# Ticket: Drop the convention "A self-test asserts what it builds"

<!-- Filed by the design revision of 2026-12-24, a rule to drop (NUC-design-is-revised §7). The
     maintainer decided on 2026-12-24 to drop it (question 4 (a) of the revision of 2026-12-24).
     Evidence: no commit message, hand-off, or review since the revision of 2026-12-23 (3) names
     the entry, and the project's self-tests written since then, those of the mutants sensor (#50,
     #56, #67) and of the load test (#52), write their own fixtures for reasons of their own. The
     entry came with the initial commit of the template. Its why, "so it holds in a derived project
     and after a normalization", is a duty of the template's own self-tests toward the projects
     derived from it. -->

## What to build

First the session reads each self-test under `scripts/` that is the project's, not the
template's. It keeps the entry where one of them takes a fixture from the project's ADRs or
numbers. Where one does, the ticket closes with that finding: the commit that deletes this file
names the self-test, and `docs/CONVENTIONS.md` stays.

Where none does, `docs/CONVENTIONS.md` loses the entry "A self-test asserts what it builds". Each
document that states or cites it is corrected in the same change, found by its wording and by a
search of the tree for its title.

## Acceptance criteria

- [ ] Given no project self-test that takes a fixture from the project's ADRs or numbers, when
      this ticket closes, then `docs/CONVENTIONS.md` has no entry "A self-test asserts what it
      builds", and `git grep -n "asserts what it builds" -- ':!docs/plan/'` finds nothing. The
      search leaves out `docs/plan/`, since this ticket names the entry until its closing commit
      deletes it; the session drops the entry from the *Read first* of an open ticket that cites
      it, such as ticket 03, by hand.
- [ ] Given the same, when `scripts/check-docs.sh` runs on the change, then it passes: no link or
      anchor points at the removed entry.

The reading of the self-tests is a step, not a criterion: the session reports in its hand-off
each self-test under `scripts/` it read, whether it is the project's or the template's, and
whether it takes a fixture from the project's ADRs or numbers. The review reads that report
against the files.

## Read first

- Touches: `docs/CONVENTIONS.md`, any ticket or document that names the entry
- NUC-documents-are-fixed §6, NUC-design-is-revised §7.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10. The maintainer has decided which rule goes.

- The search of the tree decides the first criterion, and the docs check the second. The reading
  of the self-tests is no test (NUC-large-work-is-planned §10, item 1); it stands as a step the
  hand-off reports, and the review judges it.
- The scope is one entry and the places that cite it; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work. It counts as
  one ticket under the cap of three.
- A wrong result shows as a citation of the entry left in the tree, which the search finds, or as
  a self-test the hand-off misreads, which the review reads; the revert undoes it. The search
  that finds nothing proves it right.
- Stop: where a document that cites the entry cannot be corrected without a decision, or where a
  self-test cannot be told the project's or the template's, the session writes what it found here
  and hands off.
