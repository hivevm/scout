//! The SNMP adapter's decoding of the VLANs of Q-BRIDGE-MIB, from the names of
//! `dot1qVlanStaticTable` and the statuses of `dot1qVlanCurrentTable`, fed with answers the input
//! makes up (OPS-rust-toolchain-gated-by-nuc §10, API-bridge-and-resolution-entries §31). Its
//! seeds and crash inputs live under `crates/adapter-snmp/tests/fuzz/snmp_vlans/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::Vlans, script);
});
