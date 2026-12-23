# Ticket: Drop the convention on fallbacks once the mutants sensor stands

<!-- Filed by the design revision of 2026-12-23 (3). A rule to drop, for the maintainer to decide
     (NUC-design-is-revised §7). Evidence that it prevented nothing since the revision of
     2026-12-23 (2): an untested arm or fallback was a review finding in four of ten merges,
     though every implementer had the convention to hand. -->

## What to build

The entry "A fallback stands only with the test that reaches it" of `docs/CONVENTIONS.md` asks
for what no reader can see in a diff: that a test reaches each arm. Since the last revision it
prevented none of these findings:

- the review of ticket 10 of snmp-discovery (#31): the clamp of the hop limit untested
  (finding 2); the 503 of `App::open`, the 404 of a run, and `Gate::dispatch` untested
  (finding 8);
- the review of ticket 05 of revision-2026-12-23b (#34): a table cut off before its first entry,
  decided by no test (lesser 1);
- the review of ticket 06 of revision-2026-12-23b (#35): the `ifDescr` fallback untested
  (lesser 2);
- the review of ticket 01 of revision-2026-12-23b (#38): no test pruned a key without a complete
  list (must-fix 1).

OPS-mutants-on-the-diff (proposed) and ticket 04 of revision-2026-12-23 put a sensor in its
place: a mutant on an arm nothing reaches survives. When that sensor runs in
`scripts/check-all.sh`, the entry goes, and each open ticket that cites it, such as ticket 04 of
revision-2026-12-23b and tickets 02 and 03 of this revision, reads the sensor instead.
No ADR or criterion cites the entry.

## Acceptance criteria

- [ ] Given the mutants sensor in `scripts/check-all.sh`, when this ticket lands, then
      `docs/CONVENTIONS.md` holds no entry on fallbacks, and no ticket under `docs/plan/` names
      it.

## Read first

- Touches: `docs/CONVENTIONS.md`, and each ticket under `docs/plan/` that still names the entry
  when this one lands (today 04 of `revision-2026-12-23b`, 02 and 03 of this revision)
- ADRs: OPS-mutants-on-the-diff, NUC-design-is-revised.

## Blocked by

- docs/plan/revision-2026-12-23/04-sensor-mutants-on-the-diff.md

## Mode

with the human: the maintainer decides what is dropped (NUC-design-is-revised §7).
