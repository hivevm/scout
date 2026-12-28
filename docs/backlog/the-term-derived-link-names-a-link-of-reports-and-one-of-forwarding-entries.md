# The term derived link names a link of reports and one of forwarding entries

**Observed:** `docs/GLOSSARY.md` (*Link*) says a derived link rests on forwarding entries alone,
in the state derived (ARC-links-derived-from-forwarding-tables). `docs/ARCHITECTURE.md`, the
module comment of `crates/mod-topology/src/lib.rs`, and the comment of its topology function say
"a derived link with the same two ends joins its reports" to a link set by hand. There the term
means a link that reports derive, as ARC-hand-set-links-are-corrections words it. One term
stands for two things.

The whole-branch review of the spec endpoints-from-mac-and-arp-tables found it on 2026-12-28.

**Proposed:** the architecture and the comments of `mod-topology` name a link of reports as a
link the reports derive, or another term the glossary defines, and keep "derived link" for the
state derived. ARC-hand-set-links-are-corrections is accepted and keeps its wording until an ADR
supersedes it or a normalization restates it.
