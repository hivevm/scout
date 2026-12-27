//! The SNMP adapter's decoding of the forwarding table of BRIDGE-MIB and the map of its bridge
//! ports, fed with answers the input makes up (OPS-rust-toolchain-gated-by-nuc §10). Its seeds and
//! crash inputs live under `crates/adapter-snmp/tests/fuzz/snmp_forwarding/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::Forwarding, script);
});
