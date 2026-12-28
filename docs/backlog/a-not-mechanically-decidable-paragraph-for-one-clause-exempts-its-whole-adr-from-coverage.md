# A paragraph not mechanically decidable for one clause exempts its whole ADR from coverage

**Observed:** A finding about the template's rule
[NUC-decisions-cite-tests §4](../adr/NUC-decisions-cite-tests.md)
(NUC-template-learns-from-projects §1). Clause 3 fails `nuc check` on an accepted ADR that no
marker cites. Clause 4 lets an ADR whose decision no test can decide say so in a paragraph
`**Not mechanically decidable:**`, and that paragraph exempts the whole ADR from clause 3. The
paragraph names no clause, so it exempts an ADR whose other clauses tests decide as well.

Scenario:
[API-endpoints-continued-by-their-device](../adr/API-endpoints-continued-by-their-device.md) carries
such a
paragraph for clause 3 alone, and
[API-forwarding-and-resolution-entries](../adr/API-forwarding-and-resolution-entries.md) one for
clause 8 alone. Both name the tests that decide their other clauses. Once both are accepted, a
branch that drops every `Verifies:` marker citing them still passes `nuc check`. At `c9724e2` of
the plan endpoints-from-mac-and-arp-tables, 14 of the 18 accepted project ADRs and 3 of the 5
proposed ones carry such a paragraph, so coverage guards few of the project's ADRs.

Clause 4 lets the paragraph qualify "only when a human decides it, or when it governs how the
project works". Whether a paragraph for one clause among tested ones qualifies is the
maintainer's to read. The review of that plan, round 5, found the case. The check itself cannot
tell a paragraph for the whole decision from one for a single clause.

**Where:** NUC-decisions-cite-tests §3 and §4; the coverage rule of `nuc check`, in
hivevm/nuc-tools; the *Enforcement* of the project ADRs that carry the paragraph.

Drafted: 2026-12-28
