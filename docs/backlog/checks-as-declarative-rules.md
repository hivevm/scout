# Declarative rules held the Dev Container check, not the traceability and docs checks

**Observed:** Three throwaway spikes wrote the rules of `scripts/check-devcontainer.sh`,
`scripts/check-traceability.sh`, and four rules of `scripts/check-docs.sh` as TOML, read by a small
engine, and ran them against the fixture tables of those checks. The Dev Container rules held in
files, patterns, JSON and TOML values, existence, and equal sets, with no condition and no join.
The traceability and docs rules did not: they needed a record per line that inherits the fields of
its file, joins across files, conditions on a status, and a first, last, and distinct result to
match what bash reports. Each step made the format more of a Datalog-like query language, a second
language for every contributor to learn, version, and debug. A port of the checks, as to `nuc`, can
take two tiers instead:

- declared rules: files, patterns, values, existence, and sets, with no condition and no join, the
  vocabulary a project could write its own rules in;
- rules `nuc` carries: the rest, over one model of ADRs, Markdown, and markers, with their messages,
  clause citations, finding keys, and parameters kept as data in the tree, so a normalization map
  moves them without code.

Rego, CUE, or a dialect of our own would bring that second language, and the first two a runtime
dependency. Whoever ports the checks decides; the parked `NUC-checks-run-by-nuc` is where an ADR
on it would go.

The spikes also showed a method worth keeping. Running two implementations over the same tree and
comparing their findings found behaviours no row of a fixture table held: the fences, link titles,
line anchors, section anchors, and inactive ADRs that #125 pins. A port to `nuc` can run against
the bash checks the same way, on the fixture trees and on this repository, until the findings
agree.

**Where:** the port of `scripts/check-*.sh` to `nuc` in nuc-tools; the ADR on the parked branch
`docs/nuc-checks-run-by-nuc`.
