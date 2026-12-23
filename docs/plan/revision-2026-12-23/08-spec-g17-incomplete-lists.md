# Ticket: Draft — say in G-17 what an incomplete list marks

<!-- Filed by the design revision of 2026-12-23. A drafted change of the specification, which is
     the maintainer's (NUC-documents-are-fixed §2). -->

## What to build

G-17 of `docs/SPECIFICATION.md` reads: "When a list was read incompletely or a device did not
answer, the system shall remove nothing; it shall mark links and entries as stale instead."

The work decided otherwise for an incomplete list:

- `mod-topology` lets an incomplete list of neighbours add to the earlier list and remove nothing.
  It marks nothing stale for it. A link is stale only where a device at an end is silent: the
  latest failure list of every address it was asked at says it did not answer
  (API-failures-are-complete-lists). The tests of `crates/mod-topology/tests/links.rs` decide
  this, and so do the criteria of tickets 16 and 17 of `snmp-discovery`.
- Ticket 14 of `snmp-discovery` decides the same for the components, interfaces, and addresses of
  a device: an incomplete list only adds.
- Story 13 of `docs/plan/snmp-discovery/spec.md` still says that "an incompletely read table" leaves
  its links as stale.

So the specification asks for a mark that no test decides. The maintainer chooses one:

- **(a) reword G-17** to what the work decided. Draft:

  > 17. **G-17** — When a list was read incompletely or a device did not answer, the system shall
  >     remove nothing. It shall mark as stale what a device that did not answer reported before.

- **(b) or keep G-17** and file a ticket that marks as stale each link and entry that an incomplete
  list did not name again. Ticket 14 or 16 of `snmp-discovery` would then change before it starts.

No accepted ADR cites G-17 by its words.

On 2026-12-23 the maintainer decided that this draft and the draft of ticket 07 (G-8) are shown
to him, and that he is offered option (a). `docs/SPECIFICATION.md` stays as it is until he lands
his choice himself.

## Acceptance criteria

- [ ] Given the maintainer's choice, when it lands, then this file is deleted in that commit, and
      story 13 of the feature spec says the same as G-17.
- [ ] Given a landed change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `docs/SPECIFICATION.md` (G-17), by the maintainer alone;
  `docs/plan/snmp-discovery/spec.md` (story 13).
- `docs/plan/snmp-discovery/14-complete-component-lists.md`,
  `docs/plan/snmp-discovery/16-topology-links-stored.md`.
- Glossary: Complete list, Stale.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the maintainer lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)), and the choice changes
open tickets of `snmp-discovery`.
