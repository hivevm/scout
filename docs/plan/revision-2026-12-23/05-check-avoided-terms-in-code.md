# Ticket: Fail on a term the glossary avoids, in an identifier a change adds

<!-- Filed by the design revision of 2026-12-23. A mistake a check would have caught. Evidence:
     finding 5 of the first review of ticket 04 of snmp-discovery, fixed by 40e8cf8 "name an end's
     device EndDevice, not Node": a public type and a field used "node", which the glossary lists
     under Avoid of Device. The fix searched the class by hand. -->

## What to build

`scripts/sensor-plain-rules.sh` reports an avoided term of the glossary in the lines a change adds
to the rules, never in code. A public type `Node` reached review in ticket 04 of `snmp-discovery`.

A check of the project's own under `scripts/` reads the terms listed under *Avoid:* in
`docs/GLOSSARY.md`. It fails on each identifier that a change adds under `crates/` and `schema/` in
which such a term stands as a word part, such as `Node`, `node_id`, or `poller`. The terms are
those the glossary lists when the check runs; today they are poller, node, fingerprint, edge,
cable, sweep, and network area, and no identifier under `crates/` or `schema/` holds one. A term
inside a longer word that is not the term, such as `nodes` in `anodes`, does not count. A line may
allow a term with a comment that names the reason, for a name an outside source fixes, such as a
field of a standard MIB. `scripts/check-all.sh` runs it beside the project's other checks.

## Acceptance criteria

- [ ] Given a change that adds `pub enum Node` under `crates/`, when the check runs, then it fails
      with the file, the line, and the term, as a case of its table.
- [ ] Given a change that adds `pollers` in a comment, when the check runs, then it passes: only
      identifiers count.
- [ ] Given a line with the allow comment and its reason, when the check runs, then it passes.
- [ ] Given the tree as it stands, when `scripts/check-all.sh` runs, then it passes.

## Read first

- Touches: a new check and its self-test under `scripts/`, `scripts/check-all.sh`
- `docs/GLOSSARY.md`, its *Avoid:* lines and the paragraph above them that fixes their form.
- ADRs: NUC-checks-are-bash, NUC-documents-are-fixed (the glossary).
- Conventions: "A check's cases are a table".

## Blocked by

- None (can start immediately)

## Mode

unattended

- A test decides it: the self-test's table of cases.
- Its scope is one new check; a wrong result costs one revert.
- It touches no credential code (DEV-agent-harness).
- A wrong result shows as a red run on the tree or a case of the table that fails.
- Stop: when Rust identifiers cannot be told from comments and strings without a parser, the
  session stops, writes what a line-based check misses here, and hands off.
