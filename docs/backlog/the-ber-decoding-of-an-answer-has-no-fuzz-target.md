# The BER decoding of an answer has no fuzz target

**Observed:** Q-8 names every parser of device data. The first one an SNMP answer meets is the
BER decoding of async-snmp, in IMEdge's copy. Ticket 11 fuzzes only what `adapter-snmp` owns: the
decoding of the values of an answer into observations. The maintainer chose on 2026-12-23 to fuzz
the BER decoding as well, through the seam of `adapter-snmp`, where async-snmp offers a decoding
of an answer from bytes, and else to take it to IMEdge.

async-snmp 0.18.1 offers one: `Message::decode` of a community message and its v3 counterpart,
each from bytes. `adapter-snmp` cannot call it, though. API-snmp-through-proto-snmp §1 keeps
async-snmp out of `crates/fuzz` in any kind, and API-snmp-through-proto-snmp §4
allows it in `adapter-snmp` only as a dev-dependency, while a fuzz target builds against the
normal dependencies. `proto-snmp` exposes no decoding from bytes, and its `testing` module exposes
only the translation of an async-snmp value. A target here would need either a superseding ADR
for a normal dependency, or a decoding from bytes in `proto-snmp`.

IMEdge may fuzz the decoding where it lives, or `proto-snmp` may expose a decoding of an answer
from bytes into its own words, which the seam of `adapter-snmp` then feeds to a target of its own.

**Where:** `crates/adapter-snmp/src/fuzzing.rs` and `crates/fuzz/` here; `Message::decode` in
`vendor/async-snmp/src/message/` and the words of `crates/proto-snmp/src/` of IMEdge at the
pinned rev.
