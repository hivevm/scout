# The term derived link names a link of reports and one of forwarding entries

**Observed:** `docs/GLOSSARY.md` (*Link*) says since ticket 03 of
endpoints-from-mac-and-arp-tables that a derived link rests on forwarding entries alone: a link
in the state derived (ARC-links-derived-from-forwarding-tables). The glossary's entry *Location*,
the paragraphs of `docs/ARCHITECTURE.md` on forwarding entries and on locations,
`crates/mod-topology/src/moves.rs`, and the tests of `crates/mod-topology/tests/forwarding.rs`
and `moves.rs` use the term so. Elsewhere the same term means any link the topology derives, of
reports or of forwarding entries:

- Q-3 of `docs/SPECIFICATION.md`: "Every derived link, merge, and reachability answer names its
  evidence."
- Clauses 4 and 5 of ARC-hand-set-links-are-corrections: "the reports of a derived link with the
  same two ends", and "A derived link at a port of a link set by hand must not be listed." The
  code hides a link in the state derived there too, which
  `an_endpoint_whose_link_a_link_set_by_hand_hides_has_no_location` of
  `crates/mod-topology/tests/moves.rs` holds.
- `docs/ARCHITECTURE.md`: "The repository lists the derived devices and the derived links", "a
  derived link with the same two ends joins its reports to it, and another derived link at
  either port is not listed", and "`Inquiry::links` reads the derived links".
- The module comment of `crates/mod-topology/src/lib.rs` on a link set by hand, the comment of
  its `finish`, and the comment of `links` in `crates/core-app/src/ports.rs`.

One term stands for two things, and the specification is written in the glossary's terms. The
whole-branch review of the spec endpoints-from-mac-and-arp-tables found it on 2026-12-28, in two
rounds. It searched the glossary, the architecture, the specification, the conventions, the
README, `crates/`, and ARC-hand-set-links-are-corrections, and no other ADR.

Two remedies stand open. The glossary may give the term to the wide sense and name the narrow one
"a link in the state derived", which changes the glossary, the paragraphs of the architecture on
forwarding entries and locations, and the comments and tests of `mod-topology` that this spec
added. Or the glossary keeps the narrow sense, and the wide one gets another term, which changes
the architecture, the comments above, and Q-3, whose wording is the maintainer's. Either way
ARC-hand-set-links-are-corrections is accepted and keeps its wording until an ADR supersedes it
or a normalization restates it.

**Where:** `docs/GLOSSARY.md` (*Link*, *Location*); `docs/SPECIFICATION.md` (Q-3);
`docs/ARCHITECTURE.md` (`mod-topology`, the repository, the inquiry);
`crates/mod-topology/src/lib.rs`; `crates/core-app/src/ports.rs`; clauses 4 and 5 of
ARC-hand-set-links-are-corrections.

Drafted: 2026-12-28
