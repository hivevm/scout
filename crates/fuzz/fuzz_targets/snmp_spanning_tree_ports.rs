//! The SNMP adapter's decoding of the spanning tree state of each bridge port, from
//! `dot1dStpPortState` of `dot1dStpPortTable` and the map of the bridge ports, fed with answers
//! the input makes up (OPS-rust-toolchain-gated-by-nuc §10, API-bridge-and-resolution-entries
//! §31). Its seeds and crash inputs live under
//! `crates/adapter-snmp/tests/fuzz/snmp_spanning_tree_ports/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::SpanningTreePorts, script);
});
