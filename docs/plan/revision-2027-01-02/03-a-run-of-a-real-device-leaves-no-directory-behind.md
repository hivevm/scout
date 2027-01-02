# Ticket: A run of a real device leaves no directory behind and uses only the credentials given

<!-- Filed on 2027-01-02 by the design revision of proto-snmp-on-the-async-snmp-release, a
     candidate with its evidence. Round 1 of the review of ticket 03 of that spec had three
     must-fix findings, the first that the directories of the runs, which still held the databases
     of a real device, stayed under /tmp while the hand-off said they were thrown away. The same
     ticket made a third run with a credential the maintainer had not handed over for it, which its
     hand-off (a3992703) names under *Doubts*. The ticket said "thrown away after" and named the
     credentials, but no criterion decided either. Ticket 08 of ospf-and-bgp-neighbours, still
     open, carries the same sentence and no criterion. -->

## What to build

The open ticket that queries a real device, ticket 08 of `ospf-and-bgp-neighbours`, gains two
criteria, so that its review decides what the review of ticket 03 of
proto-snmp-on-the-async-snmp-release found by reading:

- the directories of its servers and their databases are removed before the hand-off, and the
  hand-off names each path and shows it gone;
- it makes one run per credential and device the ticket names, with the credential the maintainer
  handed over for it, and no other run; a further run waits for the maintainer's word in the
  conversation and is named in the hand-off with that word.

Nothing else of ticket 08 changes. The change is a plan change of about 15 lines. It must land
before a session claims ticket 08, which waits today for six open tickets of its own spec.

## Acceptance criteria

- [ ] Given ticket 08 of `ospf-and-bgp-neighbours`, when it is read, then it holds a criterion
      that names the removal of the servers' directories before the hand-off, decided by a command
      whose output the hand-off shows, such as `ls -d <path>` failing for each path.
- [ ] Given that ticket, when it is read, then it holds a criterion that its runs are those it
      names, each with the credential the maintainer handed over for it, and that any other run
      is made only on the maintainer's word and named in the hand-off with it.
- [ ] Given the branch, when `git diff --stat <base>...HEAD` runs, then it lists that ticket
      file, the deletion of this file, and at most a backlog entry in a commit of its own
      (NUC-large-work-is-planned §6 and §7), and `nuc gate` passes.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `docs/plan/ospf-and-bgp-neighbours/08-a-lab-router-confirms-the-readings.md`.
- NUC-large-work-is-planned §3 (the sections of a ticket); DEV-agent-harness-of-three;
  SEC-secret-scan-as-declared-check; `docs/SPECIFICATION.md`, *Constraints*, *Provenance*.
- The hand-off of ticket 03 of proto-snmp-on-the-async-snmp-release, commit a3992703, *Summary*,
  *Doubts*, and *Review*.

## Blocked by

- None (can start immediately)

## Mode

with the human. The criteria set what a session may do with the credentials of a real device and
with its data, which only the maintainer hands out and decides (the hand-off of ticket 03 of
proto-snmp-on-the-async-snmp-release, a3992703, *Doubts*). The maintainer decided on 2027-01-02
that the rule holds for ticket 08 of ospf-and-bgp-neighbours alone, and that it becomes a
convention once a second ticket of a real device is planned. Stop: where the change would reach
beyond ticket 08, the session hands off with that question, since such a rule is a convention or
an ADR, not a criterion.
