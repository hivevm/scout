# Ticket: Let the binding ADRs sensor see the paths of the project's ADRs

<!-- Filed by the design revision of 2026-12-23. Evidence: the run of
     scripts/sensor-binding-adrs.sh --path crates/ on 2026-12-23 named no ADR of the project; every
     one of the eleven fell to the prose list. The reviews of the snmp-discovery tickets
     matched the prose of the index by hand. -->

## What to build

`scripts/sensor-binding-adrs.sh` reads a path in an *Applies to* line only where it stands in
backticks. Every ADR of the project writes its paths bare, such as `crates/adapter-sqlite/`
without backticks in ARC-derivers-read-their-earlier-results. So the sensor names no project ADR
for any path. A session gets every project ADR as prose to match by hand, the reviewer as well,
and nothing tells it that the list is empty for this reason.

The accepted ADRs are immutable outside a normalization or a supersession
([NUC-decisions-are-proposed-then-accepted §6](../../adr/NUC-decisions-are-proposed-then-accepted.md)).
The maintainer decides which way:

- a normalization on the maintainer's instruction (skill `normalize`), which restates the record
  and may set the paths of each *Applies to* in backticks;
- or the record as it stands, with the sensor's prose list as the way the project's ADRs are read,
  and only new ADRs written with backticks.

Decided by the maintainer on 2026-12-23: the first. The ticket runs as a normalization he
instructed, with the skill `normalize`. A path in an *Applies to* that names a condition and not a
bound file, such as "a hand-off that changes the crates", stays in words.

API-snmp-through-proto-snmp has been accepted since the ticket was filed, so it takes part in
the normalization like the other accepted ADRs. The proposed OPS-mutants-on-the-diff already
writes its paths so. DEV-agent-harness is superseded by DEV-agent-harness-of-three; the sensor
reads no superseded ADR, so it stays as it is. Each index row mirrors its ADR's *Applies to*.

## Acceptance criteria

- [ ] Given the normalization, when the work is done, then
      `scripts/sensor-binding-adrs.sh --path crates/adapter-sqlite/` names
      API-sqlite-transaction-per-batch and ARC-derivers-read-their-earlier-results by path.
- [ ] Given API-snmp-through-proto-snmp, when the sensor runs with `--path Cargo.toml`, then it
      names that ADR by path.
- [ ] Given the tree, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `docs/adr/*.md` of the project, `docs/adr/README.md`
- `scripts/sensor-binding-adrs.sh`, its header on what a path is.
- ADRs:
  [NUC-decisions-are-proposed-then-accepted §6](../../adr/NUC-decisions-are-proposed-then-accepted.md),
  [NUC-decisions-are-proposed-then-accepted §8](../../adr/NUC-decisions-are-proposed-then-accepted.md),
  NUC-adrs-are-named-by-category.
- The skill `normalize`, which the maintainer instructed on 2026-12-23.

## Blocked by

- None (can start immediately)

## Mode

with the human: a normalization runs only on the maintainer's instruction
([NUC-decisions-are-proposed-then-accepted §8](../../adr/NUC-decisions-are-proposed-then-accepted.md)),
which he gave on 2026-12-23.
