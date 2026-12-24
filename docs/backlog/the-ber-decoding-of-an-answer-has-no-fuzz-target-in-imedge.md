# The BER decoding of an answer has no fuzz target in IMEdge

**Observed:** Q-8 names every parser of data from a device, and the first one an SNMP answer meets
is the BER decoding of async-snmp, in IMEdge's copy. The maintainer decided on 2026-12-24 that it
is fuzzed in IMEdge, where it lives, and closed ticket 11 of the design revision of 2026-12-23 (3)
with that. IMEdge held no fuzz target of the decoding at its commit 212aaa4 of 2026-12-24, so Q-8
is not yet measured for that parser.

Once IMEdge has the target, `docs/ARCHITECTURE.md` points at it in its entry on `fuzz`, and this
entry goes. Should IMEdge not take it up, the two ways the ticket named stay: a decoding from bytes
in `proto-snmp` that a target here feeds, or an ADR that allows async-snmp behind the feature
`fuzzing` of `adapter-snmp`.

**Where:** `crates/fuzz/`; `crates/adapter-snmp/src/fuzzing.rs`; IMEdge's `proto-snmp` and its copy
of async-snmp.
