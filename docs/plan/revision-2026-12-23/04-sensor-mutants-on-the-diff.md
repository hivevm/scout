# Ticket: Report the mutants that survive on the lines a branch changes

<!-- Filed by the design revision of 2026-12-23. A mistake a check would have caught: a test that
     does not decide its criterion. Evidence: finding 1 of the first review of ticket 15 of
     snmp-discovery, finding 1 of its second, and lesser findings 1 and 2 of its third; findings 5
     of the second and 4 of the third review of ticket 03; the guards deleted after the reviews of
     tickets 05, 15, and 04. Measures: the tickets 03 and 04 took four rounds of review each, three
     of them repeats. -->

## What to build

The sensor that the proposed ADR OPS-mutants-on-the-diff decides: cargo-mutants pinned in the Dev
Container and the CI job, and a sensor script under `scripts/` that runs `cargo mutants --in-diff`
on the branch's diff against its base under `crates/`, and reports each survivor and the counts.
`scripts/check-all.sh` runs it where the ADR says, once the maintainer has answered its
follow-ups.

## Acceptance criteria

- [ ] Given a branch that changes no Rust source, when the sensor runs, then it reports so and
      exits 0.
- [ ] Given a fixture crate with a branch that no test reaches, when the sensor runs on a diff
      that adds it, then it reports one survivor by file and line, and exits 0.
- [ ] Given the Dev Container and the CI job, when the pinned versions of cargo-mutants differ,
      then `scripts/host/github/check-pins.sh` fails.
- [ ] Given the branch of a past ticket replayed, such as ticket 04 of `snmp-discovery`, when the
      sensor runs, then its hand-off records the time it took, for the maintainer.

## Read first

- Touches: `.devcontainer/devcontainer.json`, `.github/workflows/checks.yml`,
  `scripts/check-all.sh`, `scripts/host/github/check-pins.sh`, a new sensor and its self-test
  under `scripts/`
- ADRs: OPS-mutants-on-the-diff (proposed), OPS-dev-container, OPS-rust-toolchain,
  NUC-checks-are-bash.
- Conventions: "A check's cases are a table", "A test decides by what it sees, never by the
  clock".

## Blocked by

- None (can start immediately); the ADR it implements is no ticket, so Mode holds the wait.

## Mode

with the human: the ADR is proposed, and its follow-ups (where the sensor runs, how long a run
may take) are the maintainer's to answer before the work starts
([NUC-decisions-are-proposed-then-accepted §4](../../adr/NUC-decisions-are-proposed-then-accepted.md)).
