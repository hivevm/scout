# Ticket: The convention on the name of an own sensor goes

<!-- Filed on 2026-12-28 by the design revision of that day, without a spec. A rule to drop
     (NUC-design-is-revised §7): the one rule added since the line of 2026-12-26, the entry of
     docs/CONVENTIONS.md "A sensor of the project's own is scripts/report-<name>.sh" (cd98463,
     the script audit of 2026-12-27), names no mistake that it prevents, and no new sensor came
     since. The maintainer decides. -->

## What to build

`docs/CONVENTIONS.md` holds the entry "A sensor of the project's own is
`scripts/report-<name>.sh`". It came from the script audit of 2026-12-27, which recorded a naming
choice the dispatcher took on the audit's recommendation. It names no mistake that happened:
no review found a sensor under another name, and no sensor was added since.
[`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) makes a rule in prose the
fallback for what no check can decide. The hand-off of that audit already said that a rule of
`nuc` could decide it. [NUC-documents-are-fixed §6](../../adr/NUC-documents-are-fixed.md) says the
same of a convention that a check can decide.

On 2026-12-28 the maintainer said yes: the entry goes.

The session deletes the entry. The two sensors keep their names and their `Verifies:` lines; no
script changes. Where the maintainer keeps the entry instead, the session deletes this ticket and
records the reason in the hand-off of its branch.

## Acceptance criteria

- [ ] Given `docs/CONVENTIONS.md`, when `grep -c 'report-<name>' docs/CONVENTIONS.md` runs, then
  it prints `0`, and the diff of the file deletes those five lines and adds none.
- [ ] Given the tree, when `git grep -n 'report-<name>'` runs, then it prints no line outside
  `docs/plan/`.
- [ ] Given the change, when `nuc check` and `nuc gate` run, then both pass, with the private
  values sensor self-test and the mutants sensor self-test among the passed labels.

## Read first

- Touches: `docs/CONVENTIONS.md`.
- The ADRs that bind the path, by `nuc sense binding-adrs --sections --path docs/CONVENTIONS.md`.
- The hand-off of the script audit of 2026-12-27, `git show ab1e40f`, its *Doubts*.

## Blocked by

- None (can start immediately)

## Mode

with the human: dropping a rule is the maintainer's decision (NUC-design-is-revised §7). Once
the maintainer says yes, the change is a deletion that `nuc gate` decides.
