# A link set by hand again unchanged after being overruled is not stored

**Observed:** A link set by hand is a `topology.correction/1` observation whose subject is its two
ends, sent as a complete list of one (API-subject-data-ends-after-absence §29, §31). The operator
sets a
link between ports A and B, then another link between A and C. The second overrules the first at
port A, since `mod-topology` takes the latest correction at a port by time observed, then by
identifier. The operator then sets the link between A and B again, unchanged. Its payload equals
the list in force of its own subject, so the repository stores nothing
(API-subject-data-ends-after-absence §31), the API answers `stored: false`, and the link between A
and C
still counts. The base behaved the same way. The review of ticket 01 of the revision of
2026-12-23 (2) found it by reading `to_store` and `by_hand::read`; no test has run it.

Two candidates: the readers rank corrections by the order stored, as the repository does, or the
REST adapter stores a correction again where a correction of another subject at one of its ports
was stored after it. The first changes ARC-hand-set-links-are-corrections §3, the second
API-subject-data-ends-after-absence §31.

**Where:** `to_store` in `crates/core-app/src/lists.rs`; `read` in
`crates/mod-topology/src/by_hand.rs`; the link endpoint in `crates/adapter-rest/src/link.rs`.
