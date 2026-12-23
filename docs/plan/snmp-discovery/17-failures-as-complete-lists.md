# Ticket: A query's failures are a complete list, so a repeated failure and a recovery count

## What to build

A device that fails, answers, and fails again with the same step and reason must count as silent,
and its links must turn stale. A device that answers, fails, and answers again with unchanged
facts must count as answering, and its links must not stay stale. Today neither holds:

- The repository drops an observation equal to the last stored one of its key. The second equal
  `collect.failure/1` is dropped, and so is every observation of an unchanged answer after a
  failure. `mod-topology` then reads the device's latest run wrong in both cases.
- The subjects differ. A failure before the engine ID is known names the asked address alone, an
  answer names the address and the engine ID, so a failure and the answer that follows it are not
  one key to the repository.

The maintainer decided on 2026-12-23 (ticket 16, question 6, answer a) that each query sends its
failures as a complete list of `collect.failure/1` under the asked address alone:

- a query without a failure sends the complete, empty list;
- an added field of `collect.failure/1` says whether the target answered;
- the list changes at each change between answer and failure, so the repository stores each
  change and drops a steady state, with no change to its key or its rule of dropping.

It touches `collector`, `adapter-snmp`, the schema of `collect.failure/1`, and `mod-topology`'s
rule of silence. The form, the added field, and the rule of silence are decided by an ADR of their
own before the code. The two criteria below come from ticket 16, which stores the links they
mark stale.

## Acceptance criteria

- [ ] Given a device that fails, answers, and fails again with the same step and reason, then its
      links are listed as stale.
- [ ] Given a device that answers, fails, and answers again with unchanged facts, then its links
      are no longer listed as stale.

## Read first

- Touches: `crates/collector/`, `crates/adapter-snmp/`, `crates/core-model/`,
  `crates/mod-topology/`, `schema/scout/collect/failure/v1/`
- Glossary: Stale, Complete list, Subject, Run.
- ARC-topology-derives-after-the-inventory (the stored links and their derive input), its
  Context's sixth question; ARC-protobuf-schemas (an added field of a schema).
- The spec's sections *Links* and *Storage*; the backlog item
  `docs/backlog/a-subject-no-longer-asked-keeps-its-lists.md`.
- Seam: the core fed with batches of generated observations, through the repository contract,
  against both adapters; the scan dispatch port for what a query sends.

## Blocked by

- docs/plan/snmp-discovery/16-topology-links-stored.md

## Mode

unattended —
- a test decides each criterion;
- the scope is what a query sends on failure, one schema's added field, and one domain module's
  rule; a wrong result costs one revert;
- it touches no credential code and fits under the cap of two;
- a wrong count of silence shows in the criteria's tests, run against both adapters;
- stop: the ADR on failures as a complete list (the subject of the list, the added field, the rule
  of silence) is written and waits for the maintainer before the code; past three failing attempts
  at one criterion. The session then writes its state and the open case here and hands off.
