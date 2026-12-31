//! The SNMP adapter's decoding of the bridge ports of BRIDGE-MIB and Q-BRIDGE-MIB, from the map of
//! the bridge ports, the port lists of `dot1qVlanCurrentTable` and `dot1qVlanStaticTable`, and the
//! PVIDs of `dot1qPortVlanTable`, fed with answers the input makes up
//! (OPS-rust-toolchain-gated-by-nuc §10, API-bridge-and-resolution-entries §31). Its seeds and
//! crash inputs live under `crates/adapter-snmp/tests/fuzz/snmp_bridge_ports/`.

#![no_main]

use adapter_snmp::fuzzing::{Path, observe};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|script: &[u8]| {
    let _ = observe(Path::BridgePorts, script);
});
