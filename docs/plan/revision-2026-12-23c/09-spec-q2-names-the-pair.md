# Ticket: Draft — Q-2 names the pair at a rate of one per second

<!-- Filed by the design revision of 2026-12-23 (3). A drafted change of the specification, which
     is the maintainer's (NUC-documents-are-fixed §2). The question it answers was due in ticket
     08 of revision-2026-12-23b (#33), whose worker ran unattended and could not ask it. -->

## What to build

Q-2 of `docs/SPECIFICATION.md` reads, in its measure: "a simulated run holds the configured rate,
but for the one request a library repeats after a device's agent restarted".

The doc of `Pacer` in `crates/collector/src/lib.rs` states two exceptions to the rate per
target: that repeat, and a pair, a request the reader's library sends together with one of its
own, such as an SNMPv3 engine discovery. At a rate of one per second, a pair is two requests in
one second. Q-2 names the repeat alone, so at that rate the system does not hold what Q-2
measures, and no test of Q-2 says so.

The draft for the maintainer to land or reject:

> - **Q-2** — Non-intrusiveness: discovery must never disturb the network it observes. The
>   system only reads and never writes a device's configuration. It never contacts an excluded
>   address. It keeps to a configurable rate per collector and per target. Measured by tests that
>   no adapter issues a write operation, that no packet reaches an excluded address, and that a
>   simulated run holds the configured rate, but for the one request a library repeats after a
>   device's agent restarted, and for a request a library sends together with one of its own at
>   a rate of one per second.

The other way is to keep Q-2 and have the pacer hold a pair at one per second as well, which is
a change of the code, not of the specification.

No accepted ADR cites Q-2 for the rate; API-snmp-through-proto-snmp names the restart repeat.

The maintainer decided on 2026-12-23 to land the draft above: Q-2 names the pair. The pacer keeps
the pair, and no ticket for the pacer is filed.

## Acceptance criteria

- [ ] Given the maintainer's decision to land the draft, when this ticket closes, then Q-2 names
      both exceptions, and the doc of `Pacer` cites Q-2 for both.

## Read first

- Touches: `docs/SPECIFICATION.md` (Q-2), `crates/collector/src/lib.rs` (the doc of `Pacer`)
- ADRs: API-snmp-through-proto-snmp, ARC-collector-between-core-and-protocols.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the maintainer's (NUC-documents-are-fixed §2), and he lands
this ticket himself.
