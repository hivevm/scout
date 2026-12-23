# Ticket: State the exceptions to the rate per target once

<!-- Filed by the design revision of 2026-12-23 (2). A concept spread over several files.
     Evidence: the third round of the review of ticket 08 of `snmp-discovery` found the doc of the
     `Pacer` drifted (b056c16), after 3843a16 had edited three statements together. -->

## What to build

The two exceptions to the rate per target, the SNMPv3 engine discovery that takes two slots and
the one repeat after an agent restarted, stand in `crates/adapter-snmp/src/session.rs`, twice in
`crates/collector/src/lib.rs`, and in `docs/ARCHITECTURE.md`. The doc of the `Pacer` states them
whole; the other places name them by a link to it.

## Acceptance criteria

- [ ] Given the crates and the overview, when they are searched for the restart repeat, then one
      doc comment states it and the others link to it.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `crates/collector/src/lib.rs`, `crates/adapter-snmp/src/session.rs`,
  `docs/ARCHITECTURE.md` (the `collector` and `adapter-snmp` entries)
- ADRs: API-snmp-through-proto-snmp.
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

with the human: the adapter holds credentials in memory (DEV-agent-harness-of-three), and Q-2
may still change the text (see the revision's questions for the maintainer).
