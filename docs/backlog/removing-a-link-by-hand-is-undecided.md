# Removing a link by hand is undecided

**Observed:** Ticket 18 lets an operator set a link by hand as a `topology.correction/1`
observation, which `mod-topology` keeps over every derivation. Nothing removes a link: neither a
link set by hand that turned out wrong, nor a derived link the operator knows is false. The
maintainer left removal out of tickets 06 and 18 on 2026-12-23 (question 6a of
API-rest-on-axum-with-tokens). Ticket 18 kept it out too: its correction has the one action "set"
for now, so a removal can be added later without a new version
(ARC-hand-set-links-are-corrections, answer 3a).

**Where:** `topology.correction/1` of ticket 18; the rule of the link set by hand in
`crates/mod-topology/`; the link endpoints of `crates/adapter-rest/`.
