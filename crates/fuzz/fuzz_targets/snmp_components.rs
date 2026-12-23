//! The SNMP adapter's decoding of the components of ENTITY-MIB, fed with answers the input makes up
//! (OPS-rust-toolchain-with-fuzzing §10). Its seeds and crash inputs live under
//! `crates/adapter-snmp/tests/fuzz/snmp_components/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::Components, script);
});
