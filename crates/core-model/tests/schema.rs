//! The schemas under `schema/`: recorded bytes of each version of each kind still decode, and the
//! envelope keeps every field and the payload as sent.

use std::path::{Path, PathBuf};

use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::aggregate_port::v1::AggregatePort;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::correction::v1::{Correction, correction::Action};
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::schema::net::address::v1::Address;
use core_model::schema::net::resolution::v1::Resolution;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::schema::topology::neighbor::v1::Neighbor;
use core_model::{Batch, Identifier, Job, Kind, Observation, Source};
use prost::Message;

fn schema_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema")
}

/// The bytes of a recorded file: hexadecimal digits, with `#` starting a comment.
fn recorded(package: &str) -> Vec<u8> {
    let path = schema_root()
        .join("recorded")
        .join(format!("{package}.hex"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} — every version of every kind needs recorded bytes",
            path.display()
        )
    });
    let digits: String = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .flat_map(str::split_whitespace)
        .collect();
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).expect("hexadecimal digits"))
        .collect()
}

fn packages(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            packages(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "proto") {
            let text = std::fs::read_to_string(&path).unwrap();
            let package = text
                .lines()
                .find_map(|line| line.strip_prefix("package "))
                .and_then(|rest| rest.strip_suffix(';'))
                .unwrap_or_else(|| panic!("{}: no package line", path.display()));
            found.push(package.to_owned());
        }
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn every_schema_package_has_recorded_bytes() {
    let mut found = Vec::new();
    packages(&schema_root().join("scout"), &mut found);
    assert!(!found.is_empty());
    for package in found {
        assert!(
            !recorded(&package).is_empty(),
            "{package}: recorded bytes are empty"
        );
    }
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_reachable_v1_still_decodes() {
    let reachable = Reachable::decode(recorded("scout.discovery.reachable.v1").as_slice()).unwrap();
    assert_eq!(reachable.address, "192.0.2.10");
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_envelope_v1_still_decodes() {
    let batch = Batch::decode(recorded("scout.envelope.v1").as_slice()).unwrap();
    assert_eq!(batch.observations.len(), 1);
    let observation = &batch.observations[0];
    assert_eq!(observation.id, "o1");
    assert_eq!(observation.scope, "lab");
    assert_eq!(observation.observed_at_ms, 1_766_400_000_000);
    assert_eq!(observation.kind, Some(Kind::of("discovery.reachable", 1)));
    assert_eq!(
        observation.subject,
        vec![Identifier::of("address", "192.0.2.10")]
    );
    assert!(observation.complete);
    let source = observation.source.as_ref().unwrap();
    assert_eq!(
        (
            source.collector.as_str(),
            source.adapter.as_str(),
            source.run.as_str()
        ),
        ("c1", "a1", "r1")
    );
    let reachable = Reachable::decode(observation.payload.as_slice()).unwrap();
    assert_eq!(reachable.address, "192.0.2.10");
}

// Verifies: ARC-protobuf-schemas
#[test]
fn the_envelope_survives_encoding_with_the_payload_as_sent() {
    let mut payload = Reachable {
        address: "192.0.2.10".into(),
    }
    .encode_to_vec();
    // Field 15 of a later version of the kind, unknown to version 1.
    payload.extend_from_slice(&[0x7a, 0x03, b'n', b'e', b'w']);
    let observation = Observation {
        id: "o1".into(),
        source: Some(Source {
            collector: "c1".into(),
            adapter: "a1".into(),
            run: "r1".into(),
        }),
        observed_at_ms: 1_766_400_000_000,
        scope: "lab".into(),
        subject: vec![Identifier::of("address", "192.0.2.10")],
        kind: Some(Kind::of("discovery.reachable", 1)),
        complete: true,
        payload: payload.clone(),
    };
    let decoded = Observation::decode(observation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, observation);
    assert_eq!(decoded.payload, payload);
    // The payload still decodes as version 1, which skips the field it does not know.
    assert_eq!(
        Reachable::decode(decoded.payload.as_slice())
            .unwrap()
            .address,
        "192.0.2.10"
    );
}

#[test]
fn a_kind_reads_as_name_and_version() {
    assert_eq!(
        Kind::of("topology.neighbor", 1).to_string(),
        "topology.neighbor/1"
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_system_v1_still_decodes() {
    let system = System::decode(recorded("scout.inventory.system.v1").as_slice()).unwrap();
    assert_eq!(
        system,
        System {
            name: "sw1".into(),
            description: "Switch".into(),
            object_id: "1.3.6.1.4.1.890.1.15".into(),
            uptime_centiseconds: 12_345,
            services: 6,
            vendor: String::new(),
            model: String::new(),
        }
    );
}

// Verifies: ARC-protobuf-schemas G-3
/// The bytes recorded before the fields `vendor` and `model` read them as empty: a vendor known by
/// its number alone, and no model. Those recorded with them read both.
#[test]
fn recorded_system_v1_reads_vendor_and_model_empty_before_the_fields_and_set_with_them() {
    let before = System::decode(recorded("scout.inventory.system.v1").as_slice()).unwrap();
    assert_eq!((before.vendor.as_str(), before.model.as_str()), ("", ""));
    let with = System::decode(recorded("scout.inventory.system.v1.vendor").as_slice()).unwrap();
    assert_eq!(
        with,
        System {
            name: "sw1".into(),
            description: "XS-24".into(),
            object_id: "1.3.6.1.4.1.890.1.15".into(),
            uptime_centiseconds: 12_345,
            services: 2,
            vendor: "Acme".into(),
            model: "XS-24".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_component_v1_still_decodes() {
    let component = Component::decode(recorded("scout.inventory.component.v1").as_slice()).unwrap();
    assert_eq!(
        component,
        Component {
            name: "Unit 1".into(),
            class: "chassis".into(),
            model: "GS1915".into(),
            serial_number: "S1".into(),
            firmware: "4.80".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_interface_v1_still_decodes() {
    let interface = Interface::decode(recorded("scout.inventory.interface.v1").as_slice()).unwrap();
    assert_eq!(
        interface,
        Interface {
            index: 1,
            name: "port1".into(),
            r#type: 6,
            mac: "00:11:22:33:44:55".into(),
            speed_bps: 1_000_000_000,
            admin_state: "up".into(),
            oper_state: "down".into(),
            description: String::new(),
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_net_address_v1_still_decodes() {
    let address = Address::decode(recorded("scout.net.address.v1").as_slice()).unwrap();
    assert_eq!(
        address,
        Address {
            address: "192.0.2.10".into(),
            interface_index: 1,
            prefix_length: 24,
        }
    );
}

// Verifies: ARC-protobuf-schemas API-forwarding-and-resolution-entries G-10
#[test]
fn recorded_net_resolution_v1_still_decodes() {
    let resolution = Resolution::decode(recorded("scout.net.resolution.v1").as_slice()).unwrap();
    assert_eq!(
        resolution,
        Resolution {
            address: "192.0.2.30".into(),
            mac: "00:00:5e:00:53:30".into(),
            interface_index: 2,
            r#type: "dynamic".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries G-11
#[test]
fn recorded_inventory_vlan_v1_still_decodes() {
    let vlan = Vlan::decode(recorded("scout.inventory.vlan.v1").as_slice()).unwrap();
    assert_eq!(
        vlan,
        Vlan {
            vlan: 10,
            name: "alpha".into(),
            status: "permanent".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries G-11
#[test]
fn recorded_inventory_bridge_port_v1_still_decodes() {
    let port = BridgePort::decode(recorded("scout.inventory.bridge_port.v1").as_slice()).unwrap();
    assert_eq!(
        port,
        BridgePort {
            bridge_port: 4,
            interface_index: 7,
            tagged: vec![20, 30],
            untagged: vec![10],
            native_vlan: 10,
            state: "forwarding".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries G-11
#[test]
fn recorded_inventory_aggregate_port_v1_still_decodes() {
    let bytes = recorded("scout.inventory.aggregate_port.v1");
    let port = AggregatePort::decode(bytes.as_slice()).unwrap();
    assert_eq!(
        port,
        AggregatePort {
            interface_index: 1,
            aggregate_index: 100,
            partner_system: "00:00:5e:00:53:01".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries G-11
#[test]
fn recorded_inventory_spanning_tree_v1_still_decodes() {
    let bytes = recorded("scout.inventory.spanning_tree.v1");
    let tree = SpanningTree::decode(bytes.as_slice()).unwrap();
    assert_eq!(
        tree,
        SpanningTree {
            version: "rapid".into(),
            priority: 32_768,
            root_priority: 4_096,
            root_mac: "00:00:5e:00:53:01".into(),
            root_cost: 4,
            root_port: 3,
            root_interface_index: 103,
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_correction_v1_still_decodes() {
    let correction =
        Correction::decode(recorded("scout.inventory.correction.v1").as_slice()).unwrap();
    assert_eq!(correction.action(), Action::Split);
    assert_eq!(correction.first, [Identifier::of("address", "192.0.2.10")]);
    assert_eq!(correction.second, [Identifier::of("address", "192.0.2.11")]);
    // Recorded before a side could name devices: it names none.
    assert!(correction.first_devices.is_empty());
    assert!(correction.second_devices.is_empty());
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_topology_neighbor_v1_still_decodes() {
    let neighbor = Neighbor::decode(recorded("scout.topology.neighbor.v1").as_slice()).unwrap();
    assert_eq!(
        neighbor.management_addresses,
        ["192.0.2.20", "198.51.100.1"]
    );
}

// Verifies: ARC-protobuf-schemas API-forwarding-and-resolution-entries
#[test]
fn recorded_topology_forwarding_v1_still_decodes() {
    let forwarding =
        Forwarding::decode(recorded("scout.topology.forwarding.v1").as_slice()).unwrap();
    assert_eq!(
        forwarding,
        Forwarding {
            mac: "00:00:5e:00:53:01".into(),
            interface_index: 3,
            bridge_port: 7,
            vlan: 10,
            status: "learned".into(),
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_collect_failure_v1_still_decodes() {
    let failure = Failure::decode(recorded("scout.collect.failure.v1").as_slice()).unwrap();
    assert_eq!(
        failure,
        Failure {
            target: "192.0.2.10".into(),
            step: "system".into(),
            reason: "credentials refused".into(),
            answered: false,
        }
    );
}

// Verifies: ARC-protobuf-schemas API-subject-data-ends-after-absence
/// The bytes recorded before the field `answered` read it as unset: a target that did not answer.
/// Those recorded with it read it as set.
#[test]
fn recorded_collect_failure_v1_reads_answered_unset_before_the_field_and_set_with_it() {
    let before = Failure::decode(recorded("scout.collect.failure.v1").as_slice()).unwrap();
    assert!(!before.answered);
    let with = Failure::decode(recorded("scout.collect.failure.v1.answered").as_slice()).unwrap();
    assert_eq!(
        with,
        Failure {
            target: "192.0.2.10".into(),
            step: "interfaces".into(),
            reason: "timeout".into(),
            answered: true,
        }
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_job_v1_still_decodes() {
    let job = Job::decode(recorded("scout.job.v1").as_slice()).unwrap();
    assert_eq!(
        job,
        Job {
            run: "r1".into(),
            scope: "lab".into(),
            target: "192.0.2.20".into(),
            hop: 1,
        }
    );
}

// Verifies: ARC-protobuf-schemas ARC-hand-set-links-are-corrections
#[test]
fn recorded_topology_correction_v1_still_decodes() {
    use core_model::schema::topology::correction::v1::{
        Correction as LinkCorrection, End, Port, correction::Action as LinkAction,
    };
    let correction =
        LinkCorrection::decode(recorded("scout.topology.correction.v1").as_slice()).unwrap();
    assert_eq!(correction.action(), LinkAction::Set);
    assert_eq!(
        correction.first,
        Some(End {
            device: "lab/a".into(),
            placeholder: String::new(),
            port: Some(Port {
                interface: 1,
                name: String::new(),
            }),
        })
    );
    assert_eq!(
        correction.second,
        Some(End {
            device: String::new(),
            placeholder: "address:192.0.2.3".into(),
            port: Some(Port {
                interface: 0,
                name: "ge1".into(),
            }),
        })
    );
}
