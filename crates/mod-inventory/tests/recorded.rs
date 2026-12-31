//! The VLANs, bridge ports, aggregates, and spanning tree of the Zyxel GS1915-26HPv2, through the
//! inventory's deriver, from its recordings of G-11 by SNMPv2c and by SNMPv3
//! (API-bridge-and-resolution-entries). The device was configured with a second VLAN, one tagged
//! port, and a spanning tree. It holds no aggregate, as no second device was there to take one.
//! Every value is one `simulator record` made up.

use core_app::{DeriveInput, Deriver};
use core_model::bridge::trunk;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::{Device, Identifier, Observation};
use mod_inventory::Inventory;
use prost::Message;

/// The recordings of G-11, each by its file name.
const RECORDINGS: [(&str, &str); 2] = [
    (
        "zyxel-gs1915-26hpv2.g11.v2c.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.g11.v2c.hex"),
    ),
    (
        "zyxel-gs1915-26hpv2.g11.v3.hex",
        include_str!("../../simulator/recorded/zyxel-gs1915-26hpv2.g11.v3.hex"),
    ),
];

/// The engine ID the recordings made up for the Zyxel.
const ENGINE_ID: &str = "8000037a03020000000001";

/// The observations of a recording, in the order stored: each line that is no comment is one
/// envelope in hex.
fn recorded(recording: &str) -> Vec<Observation> {
    recording
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let bytes: Vec<u8> = (0..line.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
                .collect();
            Observation::decode(bytes.as_slice()).unwrap()
        })
        .collect()
}

/// The Zyxel as the inventory derives it from the recording `file`.
fn zyxel(file: &str, recording: &str) -> Device {
    let devices = Inventory
        .derive(&DeriveInput {
            scope: "lab".into(),
            observations: recorded(recording),
            ..DeriveInput::default()
        })
        .devices;
    let engine_id = Identifier::of("engine-id", ENGINE_ID);
    let mut zyxel: Vec<Device> = devices
        .into_iter()
        .filter(|d| d.identifiers.contains(&engine_id))
        .collect();
    assert_eq!(zyxel.len(), 1, "{file}: {zyxel:#?}");
    zyxel.remove(0)
}

// Verifies: API-bridge-and-resolution-entries G-11
/// The Zyxel lists its two VLANs, the default VLAN 1 and the VLAN 20 configured, each
/// `permanent`, by the names made up for them.
#[test]
fn recorded_zyxel_lists_its_two_vlans() {
    let vlan = |vlan: u32, name: &str| Vlan {
        vlan,
        name: name.into(),
        status: "permanent".into(),
    };
    for (file, recording) in RECORDINGS {
        assert_eq!(
            zyxel(file, recording).vlans,
            [vlan(1, "vlan-1"), vlan(20, "vlan-2")],
            "{file}"
        );
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
/// The Zyxel lists its 26 bridge ports, each at the interface of its number and untagged in the
/// VLAN 1. Port 23, its uplink, is tagged in VLAN 20 too: it is the one trunk, with the native
/// VLAN 1. The spanning tree has ports 1, 2, and 23 forwarding, those that are up, and the rest
/// disabled.
#[test]
fn recorded_zyxel_lists_its_bridge_ports_and_port_23_is_a_trunk_with_native_vlan_1() {
    let expected: Vec<BridgePort> = (1..=26)
        .map(|number| BridgePort {
            bridge_port: number,
            interface_index: number,
            tagged: if number == 23 { vec![20] } else { Vec::new() },
            untagged: vec![1],
            native_vlan: 1,
            state: if [1, 2, 23].contains(&number) {
                "forwarding"
            } else {
                "disabled"
            }
            .into(),
        })
        .collect();
    for (file, recording) in RECORDINGS {
        let ports = zyxel(file, recording).bridge_ports;
        assert_eq!(ports, expected, "{file}");
        let trunks: Vec<(u32, u32)> = ports
            .iter()
            .filter_map(|p| trunk(p).map(|native| (p.bridge_port, native)))
            .collect();
        assert_eq!(trunks, [(23, 1)], "{file}");
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
/// The Zyxel answers neither IEEE8023-LAG-MIB nor a stack of two layers, so it lists no
/// aggregate: the device holds none, and one only its vendor's table shows is a known limit.
#[test]
fn recorded_zyxel_lists_no_aggregate() {
    for (file, recording) in RECORDINGS {
        assert_eq!(zyxel(file, recording).aggregates, [], "{file}");
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
/// The Zyxel lists its spanning tree as it answered BRIDGE-MIB: its own priority 32768, and a
/// designated root of priority 0 at a MAC that names no device, at no cost and on no port. It
/// answers no `dot1dStpVersion`, so the version is empty.
#[test]
fn recorded_zyxel_lists_its_spanning_tree_without_a_version() {
    let expected = SpanningTree {
        version: String::new(),
        priority: 32_768,
        root_priority: 0,
        root_mac: "03:00:00:00:00:01".into(),
        root_cost: 0,
        root_port: 0,
        root_interface_index: 0,
    };
    for (file, recording) in RECORDINGS {
        assert_eq!(
            zyxel(file, recording).spanning_tree,
            Some(expected.clone()),
            "{file}"
        );
    }
}
