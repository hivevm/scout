# Ticket: Nothing in the tree points at the closed spec as if it stood

<!-- Filed by the design revision of 2026-12-25, the revision of the spec snmp-discovery, which
     deletes `docs/plan/snmp-discovery/spec.md`. Evidence: at 5fcdd0d, the README and the doc
     comments of four files of the crates point at "the spec" or say that the feature is being
     planned. The revision corrected the overview and the backlog entry that named the spec's path
     itself; the README and the code are filed here. A stale pointer is believed, and the case
     labels it names (D1–D4, I1–I7, T1–T9) were defined in the maintainer's concept document,
     which is not in the tree. -->

## What to build

Once the spec closes, a reader of the tree must not be sent to it, nor told that its feature is
still planned:

- `README.md`, section *Usage*, says "Nothing to use yet: the first feature … is being planned
  under `docs/plan/`". `scout serve` exists. The section says how to start it with its
  configuration file, as the doc comment of `crates/app/src/serve.rs` documents it, and where the
  API is described, in a few lines; it repeats no detail that the doc comment holds.
- The module comments of `crates/mod-discovery/tests/targets.rs`,
  `crates/mod-inventory/tests/identity.rs`, and `crates/mod-topology/tests/links.rs` name "the
  cases D1–D4 / I1–I7 / T1–T9 of the spec". The labels are kept, as the tests' names and
  comments use them, but each module comment says what the cases decide, without "of the spec".
- The module comment of `crates/simulator/src/recording.rs` cites "the spec's *Testing
  decisions*", a section of the closed spec, and "the spec's *Provenance* constraint", which is
  the specification's. It names the first by what it said, and the second as the
  specification's.

## Acceptance criteria

- [ ] Given the tree after the change, when `git grep -n -i -e "of the spec\b" -e "the spec's" --
      crates README.md` runs, then it finds nothing that means a feature spec.
- [ ] Given the README after the change, when its *Usage* section is read, then it names
      `scout serve` and its configuration file, and nothing in it says the feature is planned.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-all.sh` run, then they
      pass.

## Read first

- Touches: `README.md` (section *Usage*), `crates/mod-discovery/tests/targets.rs`,
  `crates/mod-inventory/tests/identity.rs`, `crates/mod-topology/tests/links.rs`,
  `crates/simulator/src/recording.rs` (module comments only).
- `crates/app/src/serve.rs`, its module comment; `docs/ARCHITECTURE.md`, the section *How it
  runs*.
- `docs/CONVENTIONS.md`, "A rule changes everywhere it is stated".
- The closed spec, for what its *Testing decisions* said: `git show
  5fcdd0d:docs/plan/snmp-discovery/spec.md`.

## Blocked by

- None (can start immediately)

## Mode

unattended, under NUC-large-work-is-planned §10:

- The search decides criterion 1, the reading of one section criterion 2 (a step the hand-off
  reports and the review judges, as no test decides prose), and the checks criterion 3.
- The scope is one README section and five comments; a wrong result costs one revert.
- It touches no code that DEV-agent-harness-of-three §11 keeps from unattended work, and no code
  at all but comments. It counts as one ticket under the cap of three.
- A wrong result shows as a pointer the search still finds, or as a README that states what the
  code does not, which the review reads against `serve.rs`; the revert undoes it.
- Stop: the session writes what it found here and hands off where the README would have to
  state a behaviour that no doc comment or test of `crates/app/` holds.
