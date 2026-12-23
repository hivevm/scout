# Ticket: Drop the convention "A skill points at the runner's sensor line"

<!-- Filed by the design revision of 2026-12-23: a rule to drop
     (NUC-design-is-revised §7). The maintainer decides. -->

## What to build

`docs/CONVENTIONS.md` carries the entry "A skill points at the runner's sensor line" from the
template. It tells how a skill reads a sensor. This project writes no skill of its own. No change
since the project began touched `.agents/skills/`, and no review of the work cited the entry. No
ADR, criterion, or check cites it. It prevented nothing, and it costs every session that reads the
conventions about 80 words.

Delete the entry. Should a later release of the template carry it again, the take-up may leave it
out.

The entries "A self-test asserts what it builds" and "A check's cases are a table" stay: the
project writes checks of its own (`scripts/check-build.sh`, `scripts/check-secrets.sh`, and those
of this revision), and the rule `docs/check-tables` of `scripts/check-docs.sh` holds the second.

## Acceptance criteria

- [ ] Given `docs/CONVENTIONS.md`, when the entry is deleted, then
      `grep -rn "runner's sensor line" docs/CONVENTIONS.md .agents/` finds nothing, and
      `scripts/check-all.sh` passes.

## Read first

- Touches: `docs/CONVENTIONS.md`
- ADRs: [NUC-documents-are-fixed §6](../../adr/NUC-documents-are-fixed.md),
  [NUC-design-is-revised §7](../../adr/NUC-design-is-revised.md).

## Blocked by

- None (can start immediately)

## Mode

with the human: the maintainer decides a drop
([NUC-design-is-revised §7](../../adr/NUC-design-is-revised.md)).
