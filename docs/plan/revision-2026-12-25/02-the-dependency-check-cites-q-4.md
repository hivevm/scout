# Ticket: The dependency check cites Q-4, and decides that the core names no protocol or vendor

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery. The
     spec named Q-4 among the goals it served, by "the shape of ARC-ports-and-adapters". Evidence:
     the traceability check of scripts/check-all.sh lists Q-4 among the criteria without a test
     at 5fcdd0d ("9 criteria without a test: … Q-4"), though the measure Q-4 names, a dependency
     check in every build, has run in every build since ticket 01 of snmp-discovery. No test
     decides the sentence "No protocol or vendor name appears in the core". -->

## What to build

Q-4 is measured "by a dependency check in every build". That check is
`the_workspace_keeps_the_dependency_rules` in `crates/app/tests/architecture.rs`, which decides
that the core and the domain modules depend on no adapter. It cites the ADRs it decides but not
Q-4, so the traceability check reports Q-4 as pending work.

The test must cite Q-4 where it decides it. A case of the same test file must also decide the
sentence of Q-4 that no test decides today: no protocol or vendor name appears in the code of
the core. The core is the domain logic of the glossary: the crates `core-model` and `core-app`
and the domain modules `mod-discovery`, `mod-inventory`, and `mod-topology`. The case reads
their `src/` outside comments, for a list of names it holds as literals of its own, at least
`snmp`, `lldp`, `cdp`, `fdp`, `edp`, and the vendors that `adapter-snmp` names today. It
matches a name as a word, in any case.

On 2026-12-25 the code of the core held one such use, read by hand: the fixtures of the
repository contract in `crates/core-app/src/contract.rs`, of the feature `contract`, name the
protocols `lldp` and `cdp` as values of neighbour reports. The session gives these fixtures
made-up protocol names, or lets the case pass over the contract's fixtures by a row of its table
with the reason. It writes which one it chose, and why, in the hand-off. The comments that cite
the origin of code (`proto-snmp`, Net-SNMP) are comments and stay.

## Acceptance criteria

- [ ] Given the tree after the change, when `scripts/check-traceability.sh` runs, then Q-4 is no
      longer among the criteria without a test, and the line that cites it is within 100
      columns.
- [ ] Given a copy of `core-model` with `"lldp"` written into a function outside a comment, when
      the new case runs, then it fails and names the file and the name; the hand-off shows it.
- [ ] Given a name of the list written only in a comment of `core-app` or of a domain module,
      when the case runs, then it passes.
- [ ] Given the tree after the change, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: `crates/app/tests/architecture.rs`, `crates/core-app/src/contract.rs` (only if its
  fixtures change).
- `docs/SPECIFICATION.md`, Q-4; `docs/GLOSSARY.md`, the terms *Core* and *Domain module*.
- ARC-ports-and-adapters, its *Enforcement*; NUC-decisions-cite-tests, clauses 2 to 6 (how a
  test cites a criterion).
- The helper `code_only` in `crates/app/tests/architecture.rs`, which strips comments already.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10. The maintainer answered question 2 of the
revision of 2026-12-25 on 2026-12-25: the case of names is wanted, over the whole core.

- The traceability check decides criterion 1, the case seen to fail on a copy criterion 2, the
  case itself criterion 3, and the checks criterion 4.
- The scope is one test file and, at most, the fixtures of one contract; a wrong result costs one
  revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work. It counts as
  one ticket under the cap of three.
- A wrong result shows as a case that passes on the copy of criterion 2, or as a contract test
  that changes its meaning, which the review reads; the revert undoes it.
- Stop: the session writes what it found here and hands off in any of these cases:
  - the case finds a name in the code of the core other than the contract's fixtures;
  - a fixture of the contract cannot take a made-up name without changing what a contract test
    decides, and a row that passes over it would need more than the fixtures;
  - `scripts/check-all.sh` is still red after three attempts at one cause.
