# The *Enforcement* of ARC-ports-and-adapters does not name the protocol and vendor case

**Observed:** The last point of the *Enforcement* of ARC-ports-and-adapters says that whether an
identifier of the core names a protocol or a vendor is not mechanically decidable, so review
decides it. The case `the_core_names_no_protocol_or_vendor` of the architecture test now decides
it for the names of its list. The sentence stays true for names off the list, but it no longer
says what a check covers. The ADR is immutable, so the next normalization, the maintainer's,
decides whether a successor restates it. The review of ticket 02 of the revision of 2026-12-25
found it with three gaps of the case, which the maintainer's triage of 2026-12-27 made ticket
05 of `triage-2026-12-27`; this point stays here.

**Where:** the *Enforcement* of `docs/adr/ARC-ports-and-adapters.md`;
`the_core_names_no_protocol_or_vendor` in `crates/app/tests/architecture.rs`.
