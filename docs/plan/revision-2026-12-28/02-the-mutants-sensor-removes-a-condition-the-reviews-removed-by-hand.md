# Ticket: The mutants sensor removes a condition the reviews removed by hand

<!-- Filed on 2026-12-28 by the design revision of that day, without a spec. A check to write,
     with evidence: in tickets 01, 02, 03, 04, 12, and 13 of endpoints-from-mac-and-arp-tables a
     review took out or replaced a condition, an assignment, or an argument by hand, saw every
     test pass, and made it a must-fix finding. Ticket 02 rounds 1 and 2 say it in these words:
     "cargo-mutants erzeugt diesen Mutanten nicht". -->

## What to build

The reviews of the spec endpoints-from-mac-and-arp-tables found the same gap again and again: a
branch that decides whether a list is complete or which entries count, reached by no test. The
reviewers found each by deleting or replacing a line or a conjunct and running the suite,
because the mutants sensor
([OPS-mutants-as-declared-sensor](../../adr/OPS-mutants-as-declared-sensor.md)) does not make
that mutant. The cases:

- ticket 01, `crates/adapter-snmp/src/forwarding.rs`, the assignment `cut = map.cut;`;
- ticket 02, `crates/mod-inventory/src/identity.rs`, the conjunct `found.next().is_none()`,
  and `crates/mod-inventory/src/sighting.rs`, `listed.contains(&held)` replaced by `true`;
- ticket 03, `crates/mod-topology/src/forwarding.rs`, the loop with
  `own.hold(e.reporter, &e.entry.mac)`;
- ticket 04, `crates/adapter-snmp/src/forwarding.rs`, `vlan_aware.cut` in the two
  `let cut = …` lines;
- ticket 12, `crates/mod-inventory/src/output.rs`, two patterns `[g]` widened to `[g, ..]`,
  and the filter of `resolved` in `sighting.rs`;
- ticket 13, the two retentions swapped in `prune` of `crates/adapter-sqlite/`.

The session finds out which of these mutants cargo-mutants makes, at the version the Dev
Container pins and at its latest release, by its documented mutation operators and by a run on
each case above, put back as it was before its fix in a throwaway branch. Then:

- where a release of cargo-mutants makes them, the session raises the pin, which the
  *Latitude* of the ADR allows without an ADR;
- where only an option makes them, or none does, it stops and hands the maintainer what it
  found: the *Latitude* names no such option, and a second tool is a decision of its own.

## Acceptance criteria

- [ ] Given each case above, put back without its fix, when the sensor runs by hand on it, then
  the hand-off says whether a mutant of that line survives, by its file, line, and replacement,
  or that no mutant reaches the line.
- [ ] Given a pin the session raised, when the sensor runs on the fix of ticket 02
  that bounds a held MAC address by `listed.contains(&held)` in `sighting.rs`, with its test put
  back out, then at least one mutant of that condition survives, and with its test it is caught.
- [ ] Given the change, when `nuc gate` and the mutants sensor self-test run, then both pass, and
  the pins of the Dev Container and CI agree (the pin check).

## Read first

- Touches: `.cargo/mutants.toml`, `.devcontainer/devcontainer.json`,
  `.github/workflows/checks.yml`, `scripts/report-mutants.sh`, `scripts/test-report-mutants.sh`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each,
  OPS-mutants-as-declared-sensor in full.
- The documentation of cargo-mutants on its mutation operators, at its source, not from memory.

## Blocked by

- None (can start immediately)

## Mode

with the human: whether the sensor makes these mutants at all is unknown, and where cargo-mutants
cannot, the remedy is a decision of the maintainer. Stop: no release of cargo-mutants makes a
mutant of `listed.contains(&held)`, or only an option does; the session then writes what it found
here and hands off.
