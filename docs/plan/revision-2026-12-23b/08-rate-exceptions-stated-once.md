# Ticket: State the exceptions to the rate per target once

<!-- Filed by the design revision of 2026-12-23 (2). A concept spread over several files.
     Evidence: the third round of the review of ticket 08 of `snmp-discovery` found the doc of the
     `Pacer` drifted (b056c16), after 3843a16 had edited three statements together. -->

## What to build

The two exceptions to the rate per target, the SNMPv3 engine discovery that takes two slots and
the one repeat after an agent restarted, stand in `crates/adapter-snmp/src/session.rs`, twice in
`crates/collector/src/lib.rs`, and in `docs/ARCHITECTURE.md`. The doc of the `Pacer` states them
whole; the other places name them by a link to it.

The maintainer decided on 2026-12-23 (revision questions, item 2) to reword the measure of Q-2:
"a simulated run holds the configured rate, but for the one request a library repeats after a
device's agent restarted". The reworded Q-2 lands in a change of its own to
`docs/SPECIFICATION.md`. The doc of the `Pacer` cites the reworded Q-2; this ticket does not edit
the specification.

The reworded measure names the repeat alone. The pair at a rate of one per second
(`Pacer`, "the pair is itself two requests in one second") is not in it: the session asks the
maintainer whether Q-2 names it too before it cites Q-2 for both.

## Acceptance criteria

- [ ] Given the crates and the overview, when they are searched for the restart repeat, then one
      doc comment states it and the others link to it.
- [ ] Given the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `crates/collector/src/lib.rs`, `crates/adapter-snmp/src/session.rs`,
  `docs/ARCHITECTURE.md` (the `collector` and `adapter-snmp` entries)
- ADRs: API-snmp-through-proto-snmp.
- Specification: Q-2, which the maintainer decided on 2026-12-23 to reword.
- Conventions: "A rule changes everywhere it is stated".

## Blocked by

- None (can start immediately)

## Mode

with the human: the adapter holds credentials in memory (DEV-agent-harness-of-three). If the
reworded Q-2 has not landed on `main` when the ticket starts, the session asks before it cites it.
