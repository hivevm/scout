//! Replays every input committed for the fuzz targets of `crates/fuzz`: the seeds, and each
//! input a run of a target once failed on (OPS-rust-toolchain-gated-by-nuc §14). An input that
//! crashes the decoding fails its test here on every push, until its fix lands.
//!
//! The inputs live under `tests/fuzz/<target>/`, in the script format of the seam
//! `adapter_snmp::fuzzing`.

use std::fs;
use std::path::{Path as FsPath, PathBuf};

use adapter_snmp::fuzzing::{Path, observe};
use core_model::kinds;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::address::v1::Address;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{Kind, Observation};
use prost::Message;

fn inputs_dir() -> PathBuf {
    FsPath::new(env!("CARGO_MANIFEST_DIR")).join("tests/fuzz")
}

/// The inputs of a target, by their file names, in their order.
fn inputs(path: Path) -> Vec<(String, Vec<u8>)> {
    let dir = inputs_dir().join(path.target());
    let mut inputs: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| {
            let entry = entry.expect("an entry of the inputs");
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = fs::read(entry.path()).expect("an input");
            (name, bytes)
        })
        .collect();
    inputs.sort();
    inputs
}

fn of_kind<'a>(
    observations: &'a [Observation],
    kind: (&'a str, u32),
) -> impl Iterator<Item = &'a [u8]> {
    observations
        .iter()
        .filter(move |o| o.kind == Some(Kind::of(kind.0, kind.1)))
        .map(|o| o.payload.as_slice())
}

/// Whether the observations hold one of the path's kind that a decoded value fills.
fn reaches(path: Path, observations: &[Observation]) -> bool {
    let mut payloads = match path {
        Path::System => of_kind(observations, kinds::SYSTEM),
        Path::Components => of_kind(observations, kinds::COMPONENT),
        Path::Interfaces => of_kind(observations, kinds::INTERFACE),
        Path::Addresses => of_kind(observations, kinds::NET_ADDRESS),
        Path::Lldp | Path::Cdp => of_kind(observations, kinds::NEIGHBOR),
        Path::Forwarding => of_kind(observations, kinds::FORWARDING),
        Path::VlanForwarding => of_kind(observations, kinds::FORWARDING),
        Path::Vlans => of_kind(observations, kinds::VLAN),
        Path::BridgePorts => of_kind(observations, kinds::BRIDGE_PORT),
        Path::Aggregates | Path::StackedAggregates => of_kind(observations, kinds::AGGREGATE_PORT),
        Path::SpanningTreePorts => of_kind(observations, kinds::BRIDGE_PORT),
        Path::SpanningTree => of_kind(observations, kinds::SPANNING_TREE),
        Path::Resolution | Path::MediaResolution => of_kind(observations, kinds::RESOLUTION),
    };
    payloads.any(|payload| match path {
        Path::System => System::decode(payload).is_ok_and(|s| !s.name.is_empty()),
        Path::Components => Component::decode(payload).is_ok_and(|c| !c.name.is_empty()),
        Path::Interfaces => Interface::decode(payload).is_ok_and(|i| i.index != 0),
        Path::Addresses => Address::decode(payload).is_ok_and(|a| !a.address.is_empty()),
        Path::Lldp | Path::Cdp => Neighbor::decode(payload).is_ok_and(|n| !n.name.is_empty()),
        Path::Forwarding => Forwarding::decode(payload).is_ok_and(|f| !f.mac.is_empty()),
        Path::VlanForwarding => Forwarding::decode(payload).is_ok_and(|f| f.vlan != 0),
        Path::Vlans => Vlan::decode(payload).is_ok_and(|v| v.vlan != 0),
        Path::BridgePorts => BridgePort::decode(payload).is_ok_and(|p| p.bridge_port != 0),
        Path::Aggregates | Path::StackedAggregates => {
            AggregatePort::decode(payload).is_ok_and(|p| p.aggregate_index != 0)
        }
        Path::SpanningTreePorts => BridgePort::decode(payload).is_ok_and(|p| !p.state.is_empty()),
        Path::SpanningTree => SpanningTree::decode(payload).is_ok_and(|t| t.priority != 0),
        Path::Resolution | Path::MediaResolution => {
            Resolution::decode(payload).is_ok_and(|r| !r.address.is_empty() && !r.mac.is_empty())
        }
    })
}

/// Every input of every target decodes without a crash.
// Verifies: OPS-rust-toolchain-gated-by-nuc
// Verifies: Q-8
#[test]
fn every_committed_input_decodes_without_a_crash() {
    for path in Path::ALL {
        for (_, bytes) in inputs(path) {
            let _ = observe(path, &bytes);
        }
    }
}

/// The seeds of each target reach its decoding: one of them yields an observation of the
/// target's kind with a value read from the script. A seed that no longer does gives the fuzzer
/// nothing to start from.
// Verifies: OPS-rust-toolchain-gated-by-nuc
#[test]
fn the_seeds_of_each_target_reach_its_decoding() {
    for path in Path::ALL {
        let seeds: Vec<_> = inputs(path)
            .into_iter()
            .filter(|(name, _)| name.starts_with("seed-"))
            .collect();
        assert!(!seeds.is_empty(), "{}: no seed", path.target());
        assert!(
            seeds
                .iter()
                .any(|(_, bytes)| reaches(path, &observe(path, bytes))),
            "{}: no seed reaches the decoding",
            path.target()
        );
    }
}

/// Every directory of inputs names a target, so that no input is left out of the replay.
// Verifies: OPS-rust-toolchain-gated-by-nuc
#[test]
fn every_directory_of_inputs_names_a_target() {
    let targets: Vec<&str> = Path::ALL.iter().map(|p| p.target()).collect();
    for entry in fs::read_dir(inputs_dir()).expect("the inputs") {
        let entry = entry.expect("an entry of the inputs");
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(
            entry.path().is_dir() && targets.contains(&name.as_str()),
            "tests/fuzz/{name} is no target's directory of inputs: {targets:?}"
        );
    }
}

/// The seeds of the forwarding table replay, and one of them holds a row whose index gives no MAC
/// address of six bytes: its entry comes with `mac` empty and keeps its bridge port.
// Verifies: API-forwarding-and-resolution-entries Q-8
#[test]
fn the_seeds_of_the_forwarding_table_replay_and_one_gives_an_entry_without_a_mac_address() {
    let entries: Vec<Forwarding> = inputs(Path::Forwarding)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(Path::Forwarding, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::FORWARDING.0, kinds::FORWARDING.1)))
        .map(|o| Forwarding::decode(o.payload.as_slice()).unwrap())
        .collect();
    assert!(
        entries
            .iter()
            .any(|f| f.mac.is_empty() && f.bridge_port != 0),
        "{entries:?}"
    );
}

/// The seeds of the forwarding table of Q-BRIDGE-MIB replay: one gives an entry its VLAN by the
/// map of its filtering database, and one holds a row whose index gives no MAC address of six
/// bytes, whose entry comes with `mac` empty and keeps its bridge port.
// Verifies: API-forwarding-and-resolution-entries Q-8
#[test]
fn the_seeds_of_the_vlan_aware_table_replay_and_one_gives_an_entry_without_a_mac_address() {
    let entries: Vec<Forwarding> = inputs(Path::VlanForwarding)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(Path::VlanForwarding, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::FORWARDING.0, kinds::FORWARDING.1)))
        .map(|o| Forwarding::decode(o.payload.as_slice()).unwrap())
        .collect();
    assert!(
        entries.iter().any(|f| !f.mac.is_empty() && f.vlan != 0),
        "{entries:?}"
    );
    assert!(
        entries
            .iter()
            .any(|f| f.mac.is_empty() && f.bridge_port != 0),
        "{entries:?}"
    );
}

/// The seeds of the bridge ports replay: a port untagged in a VLAN of the current table, and a
/// port tagged in it and in a VLAN whose lists only the static table gives, each with its
/// interface and its PVID.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_bridge_ports_replay_with_a_port_of_each_vlan_table() {
    let ports: Vec<BridgePort> = inputs(Path::BridgePorts)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(Path::BridgePorts, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::BRIDGE_PORT.0, kinds::BRIDGE_PORT.1)))
        .map(|o| BridgePort::decode(o.payload.as_slice()).unwrap())
        .collect();
    let port = |number: u32, tagged: &[u32], untagged: &[u32]| BridgePort {
        bridge_port: number,
        interface_index: number,
        tagged: tagged.to_vec(),
        untagged: untagged.to_vec(),
        native_vlan: 10,
        state: String::new(),
    };
    assert_eq!(ports, [port(1, &[], &[10]), port(4, &[10, 30], &[])]);
}

/// The aggregate ports the seeds of the path give.
fn seeded_aggregate_ports(path: Path) -> Vec<AggregatePort> {
    inputs(path)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(path, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::AGGREGATE_PORT.0, kinds::AGGREGATE_PORT.1)))
        .map(|o| AggregatePort::decode(o.payload.as_slice()).unwrap())
        .collect()
}

/// The seeds of the aggregate port table replay: interfaces 1 and 2 attached to the aggregate 100
/// with the partner system `00:00:5e:00:53:01`, and interface 3 to the aggregate 0.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_aggregate_port_table_replay_with_two_ports_of_aggregate_100() {
    let port = |interface_index: u32, aggregate_index: u32, partner_system: &str| AggregatePort {
        interface_index,
        aggregate_index,
        partner_system: partner_system.into(),
    };
    assert_eq!(
        seeded_aggregate_ports(Path::Aggregates),
        [
            port(1, 100, "00:00:5e:00:53:01"),
            port(2, 100, "00:00:5e:00:53:01"),
            port(3, 0, ""),
        ]
    );
}

/// The seeds of the stack table replay: interfaces 1 and 2 stacked under interface 100 of type
/// `ieee8023adLag(161)`, and the rows over 0 naming no port.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_stack_table_replay_with_two_ports_of_aggregate_100() {
    let port = |interface_index: u32| AggregatePort {
        interface_index,
        aggregate_index: 100,
        partner_system: String::new(),
    };
    assert_eq!(
        seeded_aggregate_ports(Path::StackedAggregates),
        [port(1), port(2)]
    );
}

/// The observations of the kind that the seeds of the path give, decoded.
fn seeded<M: Message + Default>(path: Path, kind: (&str, u32)) -> Vec<M> {
    inputs(path)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(path, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kind.0, kind.1)))
        .map(|o| M::decode(o.payload.as_slice()).unwrap())
        .collect()
}

/// The seeds of the spanning tree port table replay: bridge port 1 blocking on interface 101, and
/// bridge port 2 forwarding on interface 102.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_spanning_tree_port_table_replay_with_the_state_of_each_port() {
    let port = |bridge_port: u32, interface_index: u32, state: &str| BridgePort {
        bridge_port,
        interface_index,
        state: state.into(),
        ..BridgePort::default()
    };
    assert_eq!(
        seeded::<BridgePort>(Path::SpanningTreePorts, kinds::BRIDGE_PORT),
        [port(1, 101, "blocking"), port(2, 102, "forwarding")]
    );
}

/// The seeds of the group `dot1dStp` replay: a rapid spanning tree of the priority 32768, whose
/// root of the priority 4096 and the MAC address `00:00:5e:00:53:01` lies at the cost 4 beyond
/// bridge port 1, which no map gives an interface.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_spanning_tree_group_replay_with_its_root() {
    assert_eq!(
        seeded::<SpanningTree>(Path::SpanningTree, kinds::SPANNING_TREE),
        [SpanningTree {
            version: "rapid".into(),
            priority: 32_768,
            root_priority: 4_096,
            root_mac: "00:00:5e:00:53:01".into(),
            root_cost: 4,
            root_port: 1,
            root_interface_index: 0,
        }]
    );
}

/// The seeds of the VLANs replay: a VLAN of both tables takes its name and its status, one of
/// the static table alone is `inactive`, and one of the current table alone has no name.
// Verifies: API-bridge-and-resolution-entries G-11 Q-8
#[test]
fn the_seeds_of_the_vlans_replay_with_a_vlan_of_each_table() {
    let vlans: Vec<Vlan> = inputs(Path::Vlans)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(Path::Vlans, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::VLAN.0, kinds::VLAN.1)))
        .map(|o| Vlan::decode(o.payload.as_slice()).unwrap())
        .collect();
    let vlan = |number: u32, name: &str, status: &str| Vlan {
        vlan: number,
        name: name.into(),
        status: status.into(),
    };
    for expected in [
        vlan(10, "alpha", "permanent"),
        vlan(20, "beta", "inactive"),
        vlan(30, "", "dynamic"),
    ] {
        assert!(vlans.contains(&expected), "{expected:?} in {vlans:?}");
    }
}

/// The entries the seeds of a resolution table give.
fn resolution_entries(path: Path) -> Vec<Resolution> {
    inputs(path)
        .into_iter()
        .filter(|(name, _)| name.starts_with("seed-"))
        .flat_map(|(_, bytes)| observe(path, &bytes))
        .filter(|o| o.kind == Some(Kind::of(kinds::RESOLUTION.0, kinds::RESOLUTION.1)))
        .map(|o| Resolution::decode(o.payload.as_slice()).unwrap())
        .collect()
}

/// The seeds of `ipNetToPhysicalTable` replay: they give an IPv4 and an IPv6 entry, and an entry
/// of an address that is neither, sent with `address` empty, whose MAC address of five bytes is
/// sent empty.
// Verifies: API-forwarding-and-resolution-entries G-10 Q-8
#[test]
fn the_seeds_of_the_physical_resolution_table_replay_with_both_families_and_an_empty_entry() {
    let entries = resolution_entries(Path::Resolution);
    let addresses: Vec<&str> = entries.iter().map(|r| r.address.as_str()).collect();
    assert!(addresses.contains(&"192.0.2.30"), "{entries:?}");
    assert!(addresses.contains(&"2001:db8::30"), "{entries:?}");
    assert!(
        entries
            .iter()
            .any(|r| r.address.is_empty() && r.mac.is_empty() && r.interface_index != 0),
        "{entries:?}"
    );
}

/// The seeds of `ipNetToPhysicalTable` replay a row of the type `ipv6z(4)`, whose index takes 23
/// arcs after its column: its entry holds the IPv6 address without its zone, and its MAC address.
// Verifies: API-forwarding-and-resolution-entries G-10 Q-8
#[test]
fn the_seeds_of_the_physical_resolution_table_replay_a_zoned_ipv6_address_without_its_zone() {
    let entries = resolution_entries(Path::Resolution);
    assert!(
        entries
            .iter()
            .any(|r| r.address == "2001:db8::31" && r.mac == "00:00:5e:00:53:31"),
        "{entries:?}"
    );
}

/// The seeds of `ipNetToMediaTable` replay: they give an IPv4 entry, and one whose MAC address of
/// five bytes is sent empty.
// Verifies: API-forwarding-and-resolution-entries G-10 Q-8
#[test]
fn the_seeds_of_the_media_resolution_table_replay_and_one_gives_an_entry_without_a_mac_address() {
    let entries = resolution_entries(Path::MediaResolution);
    assert!(
        entries
            .iter()
            .any(|r| r.address == "192.0.2.31" && r.mac == "00:00:5e:00:53:30"),
        "{entries:?}"
    );
    assert!(
        entries
            .iter()
            .any(|r| r.address == "192.0.2.32" && r.mac.is_empty()),
        "{entries:?}"
    );
}
