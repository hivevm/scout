# Ticket: The mutants sensor removes a condition the reviews removed by hand

<!-- Filed on 2026-12-28 by the design revision of that day, without a spec. A check to write,
     with evidence: in tickets 01, 02, 03, 04, 12, and 13 of endpoints-from-mac-and-arp-tables a
     review took out or replaced a condition, an assignment, or an argument by hand, saw every
     test pass, and made it a must-fix finding. Ticket 02 rounds 1 and 2 say it in these words:
     "cargo-mutants erzeugt diesen Mutanten nicht". -->

## What to build

The reviews of the spec endpoints-from-mac-and-arp-tables found the same gap again and again: a
branch that decides whether a list is complete or which entries count, reached by no test. The
reviewers found each by deleting or replacing a line or a conjunct and running the suite,
because the mutants sensor
([OPS-mutants-as-declared-sensor](../../adr/OPS-mutants-as-declared-sensor.md)) does not make
that mutant. The cases:

- ticket 01, `crates/adapter-snmp/src/forwarding.rs`, the assignment `cut = map.cut;`;
- ticket 02, `crates/mod-inventory/src/identity.rs`, the conjunct `found.next().is_none()`,
  and `crates/mod-inventory/src/sighting.rs`, `listed.contains(&held)` replaced by `true`;
- ticket 03, `crates/mod-topology/src/forwarding.rs`, the loop with
  `own.hold(e.reporter, &e.entry.mac)`;
- ticket 04, `crates/adapter-snmp/src/forwarding.rs`, `vlan_aware.cut` in the two
  `let cut = …` lines;
- ticket 12, `crates/mod-inventory/src/output.rs`, two patterns `[g]` widened to `[g, ..]`,
  and the filter of `resolved` in `sighting.rs`;
- ticket 13, the two retentions swapped in `prune` of `crates/adapter-sqlite/`.

The session finds out which of these mutants cargo-mutants makes, at the version the Dev
Container pins and at its latest release, by its documented mutation operators and by a run on
each case above, put back as it was before its fix in a throwaway branch. Then:

- where a release of cargo-mutants makes them, the session raises the pin, which the
  *Latitude* of the ADR allows without an ADR;
- where only an option makes them, or none does, it stops and hands the maintainer what it
  found: the *Latitude* names no such option, and a second tool is a decision of its own.

## Acceptance criteria

- [ ] Given each case above, put back without its fix, when the sensor runs by hand on it, then
  the hand-off says whether a mutant of that line survives, by its file, line, and replacement,
  or that no mutant reaches the line.
- [ ] Given a pin the session raised, when the sensor runs on the fix of ticket 02
  that bounds a held MAC address by `listed.contains(&held)` in `sighting.rs`, with its test put
  back out, then at least one mutant of that condition survives, and with its test it is caught.
- [ ] Given the change, when `nuc gate` and the mutants sensor self-test run, then both pass, and
  the pins of the Dev Container and CI agree (the pin check).

## Read first

- Touches: `.cargo/mutants.toml`, `.devcontainer/devcontainer.json`,
  `.github/workflows/checks.yml`, `scripts/report-mutants.sh`, `scripts/test-report-mutants.sh`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --sections` with a `--path` for each,
  OPS-mutants-as-declared-sensor in full.
- The documentation of cargo-mutants on its mutation operators, at its source, not from memory.

## Blocked by

- None (can start immediately)

## Mode

with the human: whether the sensor makes these mutants at all is unknown, and where cargo-mutants
cannot, the remedy is a decision of the maintainer. Stop: no release of cargo-mutants makes a
mutant of `listed.contains(&held)`, or only an option does; the session then writes what it found
here and hands off.

## Where it stands (2026-12-28): the stop fired

No release of cargo-mutants makes a mutant of `listed.contains(&held)`, and no option does. The
session raised no pin, changed no file the ticket touches, and hands this to the maintainer.

**The releases.** The Dev Container and CI pin 27.1.0. It is also the latest release: `cargo
search cargo-mutants` gives 27.1.0, and its NEWS.md dates it 2026-06-02. The *Unreleased* section
of NEWS.md adds no mutation operator. It adds `--target-dir`, an `exclude_re` attribute, and one
mutant per element of a tuple return in place of their product.

**The operators,** as <https://mutants.rs/mutants.html> lists them, read on 2026-12-28:

- the body of a function replaced by a value of its return type;
- a binary operator replaced by another, such as `==` by `!=` and `&&` by `||`;
- a unary `!` or `-` deleted;
- a match arm deleted, where another arm is a wildcard;
- a match guard replaced by `true` and `false`;
- a field deleted from a struct literal that has a base expression.

No operator deletes a statement, an assignment, or a loop. No operator replaces a method call or
another boolean expression by `true`. No operator swaps arguments or widens a slice pattern. No
option or key of `.cargo/mutants.toml` adds an operator. `--skip-calls`, `--error`, and
`exclude_re` only narrow or set values.

**The runs.** Each case was put back at the commit of its ticket's branch before its fix, in a
copy under `/tmp` made by `git archive`. `cargo mutants --list --file <file>` listed the mutants
of the file. `cargo mutants --in-place --file <file> --re <mutant> --test-workspace=true` ran each
mutant of the line or of the expression around it, with the tree's own `.cargo/mutants.toml`, as
the sensor runs it.

Each item gives the case, the commit it was put back at, and the mutants of its line.

- 01, `cut = map.cut;` in adapter-snmp `forwarding.rs:29`, at `754c329`: no mutant reaches
  line 29.
- 02, the conjunct `found.next().is_none()` in `identity.rs:451`, at `52a0d89`: no mutant of the
  conjunct. Beside it, `identity.rs:452:13: replace && with || in Rules<'a>::endpoint_for` is
  caught.
- 02, `listed.contains(&held)` in `sighting.rs:332` and `333`, at `1f42223`: no mutant reaches
  either line. The 9 replacements of the body of `held` at `sighting.rs:325:5` are all caught.
  The replacement by `true`, made by hand, survives.
- 03, the loop with `own.hold(e.reporter, &e.entry.mac)` in mod-topology `forwarding.rs:80`, at
  `7777287`: no mutant of line 80. In the loop's filter, `forwarding.rs:78:36: replace == with !=
  in placed` is caught.
- 04, `vlan_aware.cut` in adapter-snmp `forwarding.rs:73` and `77`, at `e4705d8`: no mutant of
  either line. `delete field cut from struct Table expression` at `74:29` and at `78:18` are both
  unviable: E0382, a use of the moved value `cut`.
- 12, `[g]` widened to `[g, ..]` in `output.rs:117` and `120`, at `5cca3a7`: no mutant widens a
  pattern. `delete match arm Some([g])` at `117:13` and `delete match arm [g]` at `120:9` are
  caught.
- 12, the filter of `resolved` in `sighting.rs:302`, at `5cca3a7`: no mutant deletes the filter.
  `sighting.rs:302:30: delete ! in resolved` is caught.
- 13, the retentions swapped in `prune` of adapter-sqlite `lib.rs:334`, `340`, and `346`, at
  `38b160b`: no mutant reaches those lines. Only the body at `320:9` and the `+` at `350` have
  mutants.

So for every case, cargo-mutants either makes no mutant of the line or makes one that the tests
of that time caught. Only the edit the review made by hand survived. Case 02 at `1f42223` shows
it directly: with `listed.contains(&held)` replaced by `true`, `cargo test --workspace` passes,
while every mutant cargo-mutants makes of `held` is caught.

**What the maintainer decides,** since the *Latitude* of OPS-mutants-as-declared-sensor names
no such option:

- leave the gap, and the reviews keep deleting conditions by hand;
- a second tool beside cargo-mutants, which is a decision of its own. `cargo search` lists
  `cargo-schemata` ("Mutation testing for Rust that builds mutants once, as schemata"). The
  session did not read its operators;
- ask upstream for an operator that deletes a statement or replaces a boolean method call. That
  goes outside the repository and needs the maintainer's instruction.

The criteria stand as follows:

- The first is answered by the table above.
- The second needs a raised pin, and no release allows one.
- The third holds while nothing the ticket touches changed.
