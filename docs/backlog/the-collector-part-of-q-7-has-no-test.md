# The collector part of Q-7 has no test

**Observed:** Q-7 asks that the server accept observations only from enrolled collectors over
mutual TLS, measured by a test that refuses an unenrolled collector. The spec snmp-discovery ran
the collector in the server's process and said that its collector part of Q-7 stays open until
the spec that splits the collector off closes it. That spec closed on 2026-12-25 with its
`spec.md`, the one place that said so. The traceability check counts Q-7 as tested, since the
tests of the API part cite it (`crates/app/tests/rest.rs`), so it no longer lists the open part.

A spec that runs the collector in a process of its own takes it up, with enrolment, as the
glossary defines it.

**Where:** `docs/SPECIFICATION.md`, Q-7; `crates/collector/`; the entry of `collector` in
`docs/ARCHITECTURE.md`, which says it runs in the server's process.
