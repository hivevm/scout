//! The SNMP adapter's decoding of the aggregate ports of the stack table of IF-MIB, from the
//! types of the interfaces and the rows of `ifStackTable`, on a device whose
//! `dot3adAggPortTable` has no row, fed with answers the input makes up
//! (OPS-rust-toolchain-gated-by-nuc §10, API-bridge-and-resolution-entries §31). Its seeds and
//! crash inputs live under `crates/adapter-snmp/tests/fuzz/snmp_stacked_aggregates/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::StackedAggregates, script);
});
