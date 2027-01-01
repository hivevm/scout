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
    hex(&schema_root()
        .join("recorded")
        .join(format!("{package}.hex")))
}

fn hex(path: &Path) -> Vec<u8> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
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

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries G-10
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

// Verifies: ARC-protobuf-schemas API-bridge-and-resolution-entries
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

/// The text of the message a recorded file decodes to, by the package its name starts with, such
/// as `scout.collect.failure.v1` for `scout.collect.failure.v1.answered.hex`; `None` for a package
/// this test does not know.
fn decoded(stem: &str, bytes: &[u8]) -> Option<Result<String, prost::DecodeError>> {
    fn text<M: Message + Default + std::fmt::Debug>(
        bytes: &[u8],
    ) -> Option<Result<String, prost::DecodeError>> {
        Some(M::decode(bytes).map(|message| format!("{message:?}")))
    }
    use core_model::schema::topology::correction::v1::Correction as LinkCorrection;
    let segments: Vec<&str> = stem.split('.').collect();
    let version = segments.iter().position(|segment| {
        segment.len() > 1
            && segment.starts_with('v')
            && segment[1..].bytes().all(|b| b.is_ascii_digit())
    })?;
    match segments[..=version].join(".").as_str() {
        "scout.envelope.v1" => text::<Batch>(bytes),
        "scout.job.v1" => text::<Job>(bytes),
        "scout.discovery.reachable.v1" => text::<Reachable>(bytes),
        "scout.collect.failure.v1" => text::<Failure>(bytes),
        "scout.inventory.system.v1" => text::<System>(bytes),
        "scout.inventory.component.v1" => text::<Component>(bytes),
        "scout.inventory.interface.v1" => text::<Interface>(bytes),
        "scout.inventory.bridge_port.v1" => text::<BridgePort>(bytes),
        "scout.inventory.aggregate_port.v1" => text::<AggregatePort>(bytes),
        "scout.inventory.spanning_tree.v1" => text::<SpanningTree>(bytes),
        "scout.inventory.vlan.v1" => text::<Vlan>(bytes),
        "scout.inventory.correction.v1" => text::<Correction>(bytes),
        "scout.net.address.v1" => text::<Address>(bytes),
        "scout.net.resolution.v1" => text::<Resolution>(bytes),
        "scout.topology.correction.v1" => text::<LinkCorrection>(bytes),
        "scout.topology.forwarding.v1" => text::<Forwarding>(bytes),
        "scout.topology.neighbor.v1" => text::<Neighbor>(bytes),
        _ => None,
    }
}

/// Each pair of integer fields of one message that hold the same value other than 0, read from
/// the `Debug` text of a generated type: `name: 3` inside the braces of its message. A text, a
/// list, a `bool`, and an enum name are no integer there.
fn equal_integers(text: &str) -> Vec<(String, String, String)> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            while let Some(c) = chars.next() {
                match c {
                    '\\' => _ = chars.next(),
                    '"' => break,
                    _ => {}
                }
            }
            tokens.push("\"".to_owned());
        } else if c.is_alphanumeric() || c == '_' || c == '-' {
            let mut word = c.to_string();
            while let Some(&c) = chars.peek().filter(|c| c.is_alphanumeric() || **c == '_') {
                word.push(c);
                chars.next();
            }
            tokens.push(word);
        } else if !c.is_whitespace() {
            tokens.push(c.to_string());
        }
    }
    let mut found = Vec::new();
    let mut messages: Vec<Vec<(&str, &str)>> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match token.as_str() {
            "{" => messages.push(Vec::new()),
            "}" => {
                let fields = messages.pop().expect("balanced braces");
                for (j, (first, value)) in fields.iter().enumerate() {
                    for (second, other) in &fields[j + 1..] {
                        if value == other {
                            found.push((first.to_string(), second.to_string(), value.to_string()));
                        }
                    }
                }
            }
            value
                if value.parse::<i128>().is_ok_and(|v| v != 0)
                    && i >= 2
                    && tokens[i - 1] == ":"
                    && tokens
                        .get(i + 1)
                        .is_some_and(|next| next == "," || next == "}") =>
            {
                if let Some(fields) = messages.last_mut() {
                    fields.push((tokens[i - 2].as_str(), value));
                }
            }
            _ => {}
        }
    }
    found
}

/// What fails in the recorded files of `dir`: a file of a kind this test cannot decode, and two
/// integer fields of one message with the same value other than 0.
fn recorded_failures(dir: &Path) -> Vec<String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    let mut failures = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let decoded = name
            .strip_suffix(".hex")
            .and_then(|stem| decoded(stem, &hex(&path)));
        match decoded {
            None => failures.push(format!("{name}: of no kind this test decodes")),
            Some(Err(e)) => failures.push(format!("{name}: does not decode: {e}")),
            Some(Ok(text)) => {
                for (first, second, value) in equal_integers(&text) {
                    failures.push(format!("{name}: {first} and {second} both hold {value}"));
                }
            }
        }
    }
    failures
}

/// An empty directory of its own under the target's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// Verifies: ARC-protobuf-schemas
/// Two integer fields of one message with the same value pass with their tags swapped in the
/// schema, and a recorded file cannot be corrected once it has merged. So each field of the
/// recorded bytes holds a value of its own, other than 0, which the encoding leaves out.
#[test]
fn each_integer_field_of_the_recorded_bytes_holds_a_value_of_its_own() {
    let failures = recorded_failures(&schema_root().join("recorded"));
    assert!(failures.is_empty(), "{failures:#?}");
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_bytes_with_the_root_port_under_the_root_interface_too_fail_naming_both() {
    let dir = scratch("recorded-equal-integers");
    let name = "scout.inventory.spanning_tree.v1.hex";
    let text = std::fs::read_to_string(schema_root().join("recorded").join(name)).unwrap();
    // Field 7, root_interface_index, as a varint holding 3, the root port's value.
    std::fs::write(dir.join(name), format!("{text}38 03\n")).unwrap();
    assert_eq!(
        recorded_failures(&dir),
        [format!(
            "{name}: root_port and root_interface_index both hold 3"
        )]
    );
}

// Verifies: ARC-protobuf-schemas
#[test]
fn recorded_bytes_of_a_kind_the_test_cannot_decode_fail_naming_the_file() {
    let dir = scratch("recorded-unknown-kind");
    let name = "scout.inventory.unknown.v1.hex";
    std::fs::write(dir.join(name), "08 01\n").unwrap();
    assert_eq!(
        recorded_failures(&dir),
        [format!("{name}: of no kind this test decodes")]
    );
}

/// The hexadecimal digits of a message, as a recorded file holds them.
fn digits(message: &impl Message) -> String {
    message
        .encode_to_vec()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

// Verifies: ARC-protobuf-schemas
/// A list, a text, the value 0, and a field of another message are no integer field of the
/// message beside them, so equal to one of its fields they pass. Two fields of 0 are left out by
/// the encoding.
#[test]
fn recorded_bytes_compare_neither_a_list_a_text_the_value_0_nor_two_messages() {
    use core_model::schema::topology::correction::v1::{
        Correction as LinkCorrection, End, Port, correction::Action,
    };
    let dir = scratch("recorded-not-compared");
    let port = BridgePort {
        bridge_port: 10,
        interface_index: 0,
        tagged: vec![10],
        untagged: vec![10],
        native_vlan: 0,
        state: "10".into(),
    };
    std::fs::write(
        dir.join("scout.inventory.bridge_port.v1.hex"),
        digits(&port),
    )
    .unwrap();
    let end = |device: &str| End {
        device: device.into(),
        placeholder: String::new(),
        port: Some(Port {
            interface: 2,
            name: String::new(),
        }),
    };
    let link = LinkCorrection {
        action: Action::Set.into(),
        first: Some(end("lab/a")),
        second: Some(end("lab/b")),
    };
    std::fs::write(dir.join("scout.topology.correction.v1.hex"), digits(&link)).unwrap();
    let failures = recorded_failures(&dir);
    assert!(failures.is_empty(), "{failures:#?}");
}
