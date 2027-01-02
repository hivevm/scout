# The Enforcement of the proto-snmp ADR leaves to review what a test now decides

**Observed:** The *Enforcement* of API-proto-snmp-on-the-release lists, under *Not mechanically
decidable*, that `NOTICE` names no async-snmp (clause 6) and that a raise moves `NOTICE` with the
pin (clause 7), each as a matter review reads. Since ticket 01 of the revision 2027-01-02, the
architecture test decides both: `notice_violations` fails on a `NOTICE` that names async-snmp and
on a commit of `NOTICE` that differs from the `rev` of `adapter-snmp`. The ADR's text stays, as an
accepted ADR does (NUC-decisions-are-proposed-then-accepted §6). The review of ticket 01 found it
(question 3 of round 1).

**Where:** `docs/adr/API-proto-snmp-on-the-release.md`, *Enforcement*; `notice_violations` in
`crates/app/tests/architecture.rs`. The next normalization, or the next ADR that supersedes this
one, moves the two properties to what the test decides.
