# Ticket: Draft — state in G-8 the four states a link has

<!-- Filed by the design revision of 2026-12-23. A drafted change of the specification, which is
     the maintainer's (NUC-documents-are-fixed §2). No evidence is needed for a draft
     (NUC-design-is-revised §3). -->

## What to build

G-8 of `docs/SPECIFICATION.md` reads: "When devices report neighbours by LLDP, CDP, FDP, or EDP,
the system shall form one link per pair of ends, confirmed if both sides report it and one-sided
otherwise, with every report as evidence."

The 47 `Verifies:` markers that cite G-8, most in `crates/mod-topology/tests/links.rs`, decide
more:

- a link is in **conflict** where the other end is a device that reports something else at that
  port, or the reporting device at another port: neither confirmed nor one-sided;
- a link is **stale** where a device at an end is silent: the latest failure list of every
  address it was asked at says it did not answer (G-17, API-failures-are-complete-lists);
- a placeholder reached by LLDP and by CDP gives two links where the reports name it by different
  identifiers, and two reports that name each other's ports by names that resolve to no interface
  and differ give two one-sided links. The feature spec of `snmp-discovery` decided both, and
  "one link per pair of ends" holds only where the ends are known to be the same.

The draft for the maintainer to land or reject:

> 8. **G-8** — When devices report neighbours by LLDP, CDP, FDP, or EDP, the system shall form one
>    link per pair of ends it can tell apart, with every report as evidence. A link is confirmed
>    if both ends report it, in conflict if an end reports something else at that port, stale if
>    an end did not answer, and one-sided otherwise.

No accepted ADR cites G-8 by its words, so none moves. The `Verifies: G-8` markers stay.

## Acceptance criteria

- [ ] Given the draft, when the maintainer lands it, rewords it, or rejects it, then this file is
      deleted in that commit and the decision is named in its message.
- [ ] Given a landed change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `docs/SPECIFICATION.md` (G-8), by the maintainer alone.
- `crates/mod-topology/src/lib.rs`, its module doc comment on the states of a link.
- `docs/plan/snmp-discovery/spec.md`, its section on links.
- Glossary: Link, Placeholder, Stale.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the maintainer lands a change of the specification
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)).
