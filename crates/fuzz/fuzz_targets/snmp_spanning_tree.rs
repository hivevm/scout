//! The SNMP adapter's decoding of the spanning tree of a bridge, from the group `dot1dStp` and
//! `dot1dStpVersion`, read where `dot1dStpPortTable` has a row, fed with answers the input makes
//! up (OPS-rust-toolchain-gated-by-nuc §10, API-bridge-and-resolution-entries §31). Its seeds and
//! crash inputs live under `crates/adapter-snmp/tests/fuzz/snmp_spanning_tree/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::SpanningTree, script);
});
