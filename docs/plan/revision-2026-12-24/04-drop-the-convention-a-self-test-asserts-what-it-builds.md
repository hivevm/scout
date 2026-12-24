# Ticket: Drop the convention "A self-test asserts what it builds"

<!-- Filed by the design revision of 2026-12-24, a rule to drop (NUC-design-is-revised §7). The
     maintainer decides. Evidence: no commit message, hand-off, or review since the revision of
     2026-12-23 (3) names the entry, and the project's self-tests written since then, those of the
     mutants sensor (#50, #56, #67) and of the load test (#52), write their own fixtures for
     reasons of their own. The entry came with the initial commit of the template. Its why, "so it
     holds in a derived project and after a normalization", is a duty of the template's own
     self-tests toward the projects derived from it. -->

## What to build

`docs/CONVENTIONS.md` loses the entry "A self-test asserts what it builds". Each document that
states or cites it is corrected in the same change, found by its wording and by a search of the
tree for its title.

Before the change, the session reads each self-test under `scripts/` that is the project's, not
the template's, and says in the hand-off whether one takes a fixture from the project's ADRs,
scripts, or numbers. Where one does, the entry stays and the ticket closes with that finding
instead.

## Acceptance criteria

- [ ] Given the maintainer's decision to drop it, when this ticket closes, then
      `docs/CONVENTIONS.md` has no entry "A self-test asserts what it builds", and
      `grep -rn "asserts what it builds"` finds nothing outside the history.
- [ ] Given a project self-test that takes a fixture from the project's ADRs, scripts, or numbers,
      when the session reads it, then the entry stays and the hand-off names the self-test.

## Read first

- Touches: `docs/CONVENTIONS.md`, any ticket or document that names the entry
- NUC-documents-are-fixed §6, NUC-design-is-revised §7.

## Blocked by

- None (can start immediately)

## Mode

with the human: the maintainer decides which rule goes (NUC-design-is-revised §7). Once he has
decided, the change of one entry may run unattended under NUC-large-work-is-planned §10: the
criteria are decided by the search, the change is one entry, a wrong result costs one revert, it
touches no credential code, and the session stops where a document that cites the entry cannot be
corrected without a decision.
