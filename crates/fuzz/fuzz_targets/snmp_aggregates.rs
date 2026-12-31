//! The SNMP adapter's decoding of the aggregate ports of IEEE8023-LAG-MIB, from
//! `dot3adAggPortAttachedAggID` and `dot3adAggPortPartnerOperSystemID` of `dot3adAggPortTable`, fed
//! with answers the input makes up (OPS-rust-toolchain-gated-by-nuc §10,
//! API-bridge-and-resolution-entries §31). Its seeds and crash inputs live under
//! `crates/adapter-snmp/tests/fuzz/snmp_aggregates/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::Aggregates, script);
});
