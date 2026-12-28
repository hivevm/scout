# The mutants sensor makes no mutant the reviews made by hand

**Observed:** In tickets 01, 02, 03, 04, 12, and 13 of endpoints-from-mac-and-arp-tables a review
deleted or replaced a condition, an assignment, or an argument by hand, saw every test pass, and
made it a must-fix finding. The ticket named eight such edits. Ticket 02 of revision-2026-12-28
found on 2026-12-28 that cargo-mutants makes none of these mutants. The Dev Container and CI pin
27.1.0, which is also its latest release; the *Unreleased* section of its NEWS.md adds no mutation
operator. As <https://mutants.rs/mutants.html> lists them, no operator deletes a statement, an
assignment, or a loop, replaces a method call or another boolean expression by `true`, swaps
arguments, or widens a slice pattern, and no option or key of `.cargo/mutants.toml` adds one.

Each case was put back at the commit before its fix, in a copy under `/tmp`. For
each case, cargo-mutants makes no mutant of the line, or one that does not build, or one that the
tests of that time caught; the edit the review made by hand survives in every case. Case 02 at
`1f42223` shows it directly: with `listed.contains(&held)` in `sighting.rs` replaced by `true`,
`cargo test --workspace` passes, while every mutant cargo-mutants makes of `held` is caught.

**Decided:** on 2026-12-28 the maintainer left the gap for now. The reviews keep deleting
conditions by hand, and the ticket was deleted with that decision.

Candidates, for when the gap is taken up:

- a second tool beside cargo-mutants, a decision of its own (an ADR, a pin, a CI step).
  `cargo search` lists `cargo-schemata` ("Mutation testing for Rust that builds mutants once, as
  schemata"); its operators were not read;
- a request upstream for an operator that deletes a statement or replaces a boolean method call,
  on the maintainer's instruction, since it goes outside the repository;
- a release of cargo-mutants that makes these mutants: the *Latitude* of
  OPS-mutants-as-declared-sensor lets the pin rise without an ADR.

**Where:** the pin of cargo-mutants in `.devcontainer/devcontainer.json` and
`.github/workflows/checks.yml`, `.cargo/mutants.toml`, and the *Latitude* of
[OPS-mutants-as-declared-sensor](../adr/OPS-mutants-as-declared-sensor.md). The deleted ticket
lists the eight edits by file, line, and commit, with the mutants cargo-mutants makes of each
line: `git show
7f080a7:docs/plan/revision-2026-12-28/02-the-mutants-sensor-removes-a-condition-the-reviews-removed-by-hand.md`.
