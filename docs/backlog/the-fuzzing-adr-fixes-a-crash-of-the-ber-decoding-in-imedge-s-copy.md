# The fuzzing ADR fixes a crash of the BER decoding in IMEdge's copy, which the switch removes

**Observed:** [OPS-rust-toolchain-gated-by-nuc §7](../adr/OPS-rust-toolchain-gated-by-nuc.md)
says that a crash in async-snmp's decoding of the BER bytes of an answer "is fixed in IMEdge's
copy". The plan proto-snmp-on-the-async-snmp-release removes that copy: from its ticket 02 on,
the reader builds on the async-snmp 0.20.2 release from crates.io, and IMEdge holds no copy
either. The clause then names a place that is gone. Such a crash would go upstream to
async-snmp, or to IMEdge where `proto-snmp` decodes.

On 2027-01-01 the maintainer decided (decision 8 of the planning round of that plan) to leave
the ADR untouched for one sentence: the superseding ADR of that plan and
`docs/ARCHITECTURE.md` name the stale clause, and this entry takes it to the next design
revision, which decides whether the ADR is superseded.

**Where:** `docs/adr/OPS-rust-toolchain-gated-by-nuc.md`, clause 7; the entry of the fuzz targets
in `docs/ARCHITECTURE.md`, "async-snmp in IMEdge's copy, is to be fuzzed in IMEdge".
