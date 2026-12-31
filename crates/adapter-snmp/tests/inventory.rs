//! The SNMP adapter at the scan dispatch port, against an agent in the test process: what a job
//! observes of a device's system, components, interfaces, and addresses.

mod support;

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::time::Duration;

use async_snmp::{PduType, Value};
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::address::v1::Address;
use core_model::{Batch, Cipher, Credential, Digest, Identifier, Secret};
use prost::Message;
use support::{
    Agent, Objects, Relay, TARGET, decoded, dispatch, dispatch_with, failures, job, of_kind, oid,
    text,
};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
const ENTITY: [u32; 11] = [1, 3, 6, 1, 2, 1, 47, 1, 1, 1, 1];
const IF_TABLE: [u32; 9] = [1, 3, 6, 1, 2, 1, 2, 2, 1];
const IFX_TABLE: [u32; 10] = [1, 3, 6, 1, 2, 1, 31, 1, 1, 1];
const IP_ADDRESS: [u32; 9] = [1, 3, 6, 1, 2, 1, 4, 34, 1];
const IP_ADDR: [u32; 9] = [1, 3, 6, 1, 2, 1, 4, 20, 1];

/// A unit of a stack or a module of the agent's ENTITY-MIB: index, class, name, model, serial.
type Entity = (u32, i32, &'static str, &'static str, &'static str);

/// A stack of three units, each a chassis, and one module.
const STACK: [Entity; 5] = [
    (1, 11, "Stack", "", ""),
    (2, 3, "Unit 1", "TS-24", "S1"),
    (3, 3, "Unit 2", "TS-24", "S2"),
    (4, 3, "Unit 3", "TS-24", "S3"),
    (5, 9, "Slot 2", "TM-4", "M1"),
];

/// A switch with the system group, the entities, two interfaces, and two addresses.
fn switch(entities: &[Entity]) -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch, 24 ports"));
    objects.insert(
        oid(&SYSTEM, &[2, 0]),
        Value::ObjectIdentifier(async_snmp::Oid::from_slice(&[
            1, 3, 6, 1, 4, 1, 99999, 1, 1,
        ])),
    );
    objects.insert(oid(&SYSTEM, &[3, 0]), Value::TimeTicks(123_456));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-1"));
    objects.insert(oid(&SYSTEM, &[7, 0]), Value::Integer(6));
    for (index, class, name, model, serial) in entities {
        objects.insert(oid(&ENTITY, &[5, *index]), Value::Integer(*class));
        objects.insert(oid(&ENTITY, &[7, *index]), text(name));
        objects.insert(
            oid(&ENTITY, &[9, *index]),
            text(if *class == 3 { "1.2.3" } else { "" }),
        );
        objects.insert(oid(&ENTITY, &[11, *index]), text(serial));
        objects.insert(oid(&ENTITY, &[13, *index]), text(model));
    }
    // Interface 1 at 1 Gbit/s with a description; interface 2 at 10 Gbit/s, beyond ifSpeed,
    // without one.
    for (index, speed, mac, oper, name, high) in [
        (1, 1_000_000_000, 1, 1, "ge1", 1_000),
        (2, u32::MAX, 2, 2, "xe2", 10_000),
    ] {
        objects.insert(oid(&IF_TABLE, &[2, index]), text(&format!("port{index}")));
        objects.insert(oid(&IF_TABLE, &[3, index]), Value::Integer(6));
        objects.insert(oid(&IF_TABLE, &[5, index]), Value::Gauge32(speed));
        objects.insert(
            oid(&IF_TABLE, &[6, index]),
            Value::OctetString(vec![0x00, 0x00, 0x5e, 0x00, 0x53, mac].into()),
        );
        objects.insert(oid(&IF_TABLE, &[7, index]), Value::Integer(1));
        objects.insert(oid(&IF_TABLE, &[8, index]), Value::Integer(oper));
        objects.insert(oid(&IFX_TABLE, &[1, index]), text(name));
        objects.insert(oid(&IFX_TABLE, &[15, index]), Value::Gauge32(high));
    }
    objects.insert(oid(&IFX_TABLE, &[18, 1]), text("uplink to core"));
    // 192.0.2.10/24 and 2001:db8::10/64 on interface 1.
    let v4 = [1, 4, 192, 0, 2, 10];
    let v6 = [
        2, 16, 0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
    ];
    for (index, prefix) in [(&v4[..], 24), (&v6[..], 64)] {
        objects.insert(oid(&IP_ADDRESS, &oid(&[3], index)), Value::Integer(1));
        let pointer = oid(&[1, 3, 6, 1, 2, 1, 4, 32, 1, 5, 1], &oid(index, &[prefix]));
        objects.insert(
            oid(&IP_ADDRESS, &oid(&[5], index)),
            Value::ObjectIdentifier(async_snmp::Oid::from_slice(&pointer)),
        );
    }
    objects
}

fn components(batch: &Batch) -> Vec<Component> {
    decoded(batch, "inventory.component")
}

fn serials(batch: &Batch) -> Vec<String> {
    components(batch)
        .into_iter()
        .filter(|c| c.class == "chassis")
        .map(|c| c.serial_number)
        .collect()
}

fn expected_interfaces() -> Vec<Interface> {
    vec![
        Interface {
            index: 1,
            name: "ge1".into(),
            r#type: 6,
            mac: "00:00:5e:00:53:01".into(),
            speed_bps: 1_000_000_000,
            admin_state: "up".into(),
            oper_state: "up".into(),
            description: "uplink to core".into(),
        },
        Interface {
            index: 2,
            name: "xe2".into(),
            r#type: 6,
            mac: "00:00:5e:00:53:02".into(),
            speed_bps: 10_000_000_000,
            admin_state: "up".into(),
            oper_state: "down".into(),
            description: String::new(),
        },
    ]
}

/// Asserts that the batch holds what the switch of `STACK` serves, each list complete.
fn assert_switch(batch: &Batch) {
    assert_eq!(failures(batch), [], "{batch:?}");
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    // The failure list names the asked address alone (API-subject-data-ends-after-absence §23).
    let [list] = of_kind(batch, "collect.failure").try_into().unwrap();
    assert_eq!(list.subject, [Identifier::of("address", TARGET)]);
    for o in &batch.observations {
        if !std::ptr::eq(o, list) {
            assert_eq!(o.subject, subject, "{o:?}");
        }
        assert!(o.complete, "{o:?}");
    }
    assert_eq!(
        decoded::<Reachable>(batch, "discovery.reachable"),
        [Reachable {
            address: TARGET.into()
        }]
    );
    assert_eq!(
        decoded::<System>(batch, "inventory.system"),
        [System {
            name: "sw-lab-1".into(),
            description: "Test switch, 24 ports".into(),
            object_id: "1.3.6.1.4.1.99999.1.1".into(),
            uptime_centiseconds: 123_456,
            services: 6,
            // An enterprise number the adapter knows no vendor of.
            vendor: String::new(),
            model: String::new(),
        }]
    );
    let unit = |name: &str, serial: &str| Component {
        name: name.into(),
        class: "chassis".into(),
        model: "TS-24".into(),
        serial_number: serial.into(),
        firmware: "1.2.3".into(),
    };
    assert_eq!(
        components(batch),
        [
            Component {
                name: "Stack".into(),
                class: "stack".into(),
                ..Component::default()
            },
            unit("Unit 1", "S1"),
            unit("Unit 2", "S2"),
            unit("Unit 3", "S3"),
            Component {
                name: "Slot 2".into(),
                class: "module".into(),
                model: "TM-4".into(),
                serial_number: "M1".into(),
                firmware: String::new(),
            },
        ]
    );
    assert_eq!(
        decoded::<Interface>(batch, "inventory.interface"),
        expected_interfaces()
    );
    assert_eq!(
        decoded::<Address>(batch, "net.address"),
        [
            Address {
                address: "192.0.2.10".into(),
                interface_index: 1,
                prefix_length: 24,
            },
            Address {
                address: "2001:db8::10".into(),
                interface_index: 1,
                prefix_length: 64,
            },
        ]
    );
}

// Verifies: G-4
#[test]
fn a_v2c_job_observes_what_the_agent_serves() {
    let agent = Agent::start(switch(&STACK));
    assert_switch(&dispatch(&agent));
}

// Verifies: G-4
#[test]
fn a_v3_job_with_authentication_and_privacy_observes_the_same() {
    let agent = Agent::start(switch(&STACK));
    for (user, ..) in support::USERS {
        let batch = dispatch_with(&agent, Rates::default(), &[support::user(user)]);
        assert_switch(&batch);
    }
}

// Verifies: G-4
#[test]
fn each_interface_carries_its_if_alias_as_its_description_or_none() {
    let agent = Agent::start(switch(&STACK));
    let batch = dispatch(&agent);
    let descriptions: Vec<String> = decoded::<Interface>(&batch, "inventory.interface")
        .into_iter()
        .map(|i| i.description)
        .collect();
    assert_eq!(descriptions, ["uplink to core", ""]);
}

// Verifies: G-4
#[test]
fn a_system_name_serial_and_interface_name_of_octets_that_are_no_text_are_hexadecimal() {
    let mut objects = switch(&STACK);
    let octets = |bytes: &[u8]| Value::OctetString(bytes.to_vec().into());
    // Identifiers of octets that are no UTF-8, which `from_utf8_lossy` would make names that two
    // devices or two ports could share.
    objects.insert(oid(&SYSTEM, &[5, 0]), octets(&[0xff, 0x01]));
    objects.insert(oid(&ENTITY, &[11, 2]), octets(&[0xfe, 0x01]));
    objects.insert(oid(&IFX_TABLE, &[1, 1]), octets(&[0xfd, 0x01]));
    // Pin: a description is no identifier and stays text, with what is no UTF-8 replaced.
    objects.insert(oid(&SYSTEM, &[1, 0]), octets(b"Test \xff switch"));
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    let [system] = decoded::<System>(&batch, "inventory.system")
        .try_into()
        .unwrap();
    assert_eq!(system.name, "ff01");
    assert_eq!(system.description, "Test \u{fffd} switch");
    assert_eq!(serials(&batch), ["fe01", "S2", "S3"]);
    let names: Vec<String> = decoded::<Interface>(&batch, "inventory.interface")
        .into_iter()
        .map(|i| i.name)
        .collect();
    assert_eq!(names, ["fd01", "xe2"]);
}

/// The vendor and the model the system of a switch names, with this object identifier and
/// description and without ENTITY-MIB.
fn vendor_and_model(object_id: &[u32], description: &str) -> (String, String) {
    let mut objects = switch(&[]);
    objects.insert(
        oid(&SYSTEM, &[2, 0]),
        Value::ObjectIdentifier(async_snmp::Oid::from_slice(object_id)),
    );
    objects.insert(oid(&SYSTEM, &[1, 0]), text(description));
    let agent = Agent::start(objects);
    let [system] = decoded::<System>(&dispatch(&agent), "inventory.system")
        .try_into()
        .unwrap();
    (system.vendor, system.model)
}

// Verifies: G-3
#[test]
fn a_known_enterprise_number_names_its_vendor_and_a_zyxel_names_its_model_in_its_description() {
    let owned = |vendor: &str, model: &str| (vendor.to_owned(), model.to_owned());
    // A Zyxel switch without ENTITY-MIB, whose description is its model alone.
    assert_eq!(
        vendor_and_model(&[1, 3, 6, 1, 4, 1, 890, 1, 15], "XS-24"),
        owned("Zyxel", "XS-24")
    );
    // A description of more than one word names no model.
    assert_eq!(
        vendor_and_model(&[1, 3, 6, 1, 4, 1, 890, 1, 15], "XS-24 Switch"),
        owned("Zyxel", "")
    );
    // A vendor whose description is prose: its name, but no model.
    assert_eq!(
        vendor_and_model(
            &[1, 3, 6, 1, 4, 1, 9, 1, 1],
            "Cisco IOS Software, Version 15"
        ),
        owned("Cisco", "")
    );
    assert_eq!(
        vendor_and_model(&[1, 3, 6, 1, 4, 1, 2636, 1, 1], "Router"),
        owned("Juniper", "")
    );
    // A number the adapter knows no vendor of, and an identifier outside the enterprises.
    assert_eq!(
        vendor_and_model(&[1, 3, 6, 1, 4, 1, 99999, 1], "XS-24"),
        owned("", "")
    );
    assert_eq!(
        vendor_and_model(&[1, 3, 6, 1, 2, 1, 890], "XS-24"),
        owned("", "")
    );
}

// Verifies: G-17
#[test]
fn a_component_table_read_to_its_end_with_no_row_is_one_complete_empty_list() {
    let agent = Agent::start(switch(&[(5, 9, "Slot 2", "TM-4", "M1")]));
    let before = dispatch(&agent);
    assert_eq!(components(&before).len(), 1);

    // The module is removed, and the table holds no row.
    agent
        .objects
        .lock()
        .unwrap()
        .retain(|o, _| !o.starts_with(&ENTITY));
    let after = dispatch(&agent);
    let listed = of_kind(&after, "inventory.component");
    assert_eq!(listed.len(), 1, "{after:?}");
    assert!(listed[0].complete, "{listed:?}");
    assert!(listed[0].payload.is_empty(), "{listed:?}");
    assert_eq!(failures(&after), []);
}

#[test]
fn an_agent_without_entity_mib_records_no_failure_and_one_empty_component_list() {
    let agent = Agent::start(switch(&[]));
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    // Its empty table is a complete list with no entries: one complete observation that names no
    // component.
    let listed = of_kind(&batch, "inventory.component");
    assert_eq!(listed.len(), 1, "{batch:?}");
    assert!(listed[0].complete, "{listed:?}");
    assert!(listed[0].payload.is_empty(), "{listed:?}");
    assert_eq!(of_kind(&batch, "inventory.system").len(), 1);
}

#[test]
fn an_agent_with_only_the_deprecated_address_table_lists_its_addresses() {
    let mut objects: Objects = switch(&STACK)
        .into_iter()
        .filter(|(o, _)| !o.starts_with(&IP_ADDRESS))
        .collect();
    objects.insert(oid(&IP_ADDR, &[2, 198, 51, 100, 7]), Value::Integer(2));
    objects.insert(
        oid(&IP_ADDR, &[3, 198, 51, 100, 7]),
        Value::IpAddress([255, 255, 255, 0]),
    );
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(
        decoded::<Address>(&batch, "net.address"),
        [Address {
            address: "198.51.100.7".into(),
            interface_index: 2,
            prefix_length: 24,
        }]
    );
}

/// The unspecified and loopback addresses an agent may list, as indexes of `ipAddressTable`.
fn no_device_addresses() -> [Vec<u32>; 4] {
    let v6 = |last| {
        let mut index = vec![2, 16];
        index.extend([0; 15]);
        index.push(last);
        index
    };
    [
        vec![1, 4, 0, 0, 0, 0],
        vec![1, 4, 127, 0, 0, 1],
        v6(0),
        v6(1),
    ]
}

// Verifies: G-4
#[test]
fn an_unspecified_or_loopback_address_an_agent_lists_is_no_address_of_the_device() {
    let mut objects = switch(&STACK);
    for index in no_device_addresses() {
        objects.insert(oid(&IP_ADDRESS, &oid(&[3], &index)), Value::Integer(2));
    }
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    // The addresses of the switch alone, and the device is still the one at the address asked,
    // a loopback one here: assert_switch holds every subject to it.
    assert_switch(&batch);
}

// Verifies: G-4
#[test]
fn an_unspecified_or_loopback_address_of_the_deprecated_address_table_is_left_out() {
    let mut objects: Objects = switch(&STACK)
        .into_iter()
        .filter(|(o, _)| !o.starts_with(&IP_ADDRESS))
        .collect();
    for address in [[0, 0, 0, 0], [198, 51, 100, 7], [127, 0, 0, 1]] {
        objects.insert(oid(&IP_ADDR, &oid(&[2], &address)), Value::Integer(2));
    }
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    let listed: Vec<String> = decoded::<Address>(&batch, "net.address")
        .into_iter()
        .map(|a| a.address)
        .collect();
    assert_eq!(listed, ["198.51.100.7"]);
}

// Verifies: G-4
#[test]
fn an_address_table_of_only_unspecified_addresses_falls_back_to_the_deprecated_one() {
    let mut objects: Objects = switch(&STACK)
        .into_iter()
        .filter(|(o, _)| !o.starts_with(&IP_ADDRESS))
        .collect();
    objects.insert(
        oid(&IP_ADDRESS, &oid(&[3], &[1, 4, 0, 0, 0, 0])),
        Value::Integer(2),
    );
    objects.insert(
        oid(&IP_ADDR, &oid(&[2], &[198, 51, 100, 7])),
        Value::Integer(2),
    );
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    let listed: Vec<String> = decoded::<Address>(&batch, "net.address")
        .into_iter()
        .map(|a| a.address)
        .collect();
    assert_eq!(listed, ["198.51.100.7"]);
}

/// The secrets a batch must not name.
fn assert_names_no_secret(batch: &Batch, secrets: &[&str]) {
    let shown = format!("{batch:?}");
    let bytes = batch.encode_to_vec();
    for secret in secrets {
        assert!(!shown.contains(secret), "{secret} in {shown}");
        assert!(
            !bytes.windows(secret.len()).any(|w| w == secret.as_bytes()),
            "{secret} in the bytes of the batch"
        );
    }
}

// Verifies: Q-1
#[test]
fn wrong_credentials_are_a_failure_that_names_target_step_and_reason_and_no_secret() {
    let agent = Agent::start(switch(&STACK));
    let wrong = support::user_with(
        "sha-aes",
        Digest::Sha256,
        Cipher::Aes128,
        "wrong-auth-secret",
    );
    let batch = dispatch_with(&agent, Rates::default(), &[wrong]);
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.target, TARGET);
    assert_eq!(failure.step, "system");
    assert!(!failure.answered, "the target did not answer: {failure:?}");
    // The agent of the tests answers a wrong digest with no report, so its refusal reads as
    // silence.
    assert!(failure.reason.contains("timeout"), "{failure:?}");
    assert_eq!(batch.observations.len(), 1, "{batch:?}");
    assert_names_no_secret(&batch, &["wrong-auth-secret", support::PRIV_PASSWORD]);
}

#[test]
fn a_wrong_community_is_a_timeout_and_the_next_credential_is_tried() {
    let agent = Agent::start(switch(&STACK));
    let wrong = Credential::Community(Secret::new("wrong-community"));
    let batch = dispatch_with(&agent, Rates::default(), std::slice::from_ref(&wrong));
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(
        (failure.target.as_str(), failure.step.as_str()),
        (TARGET, "system")
    );
    assert!(failure.reason.contains("timeout"), "{failure:?}");
    assert_names_no_secret(&batch, &["wrong-community"]);

    let batch = dispatch_with(&agent, Rates::default(), &[wrong, support::community()]);
    assert_switch(&batch);
}

/// A query whose ifTable is cut off: the agent answers the first two rows of each column, then
/// nothing in time.
fn cut_off_interfaces() -> Batch {
    let stalled = |oid: &[u32]| {
        oid.starts_with(&IF_TABLE)
            && oid.len() == IF_TABLE.len() + 2
            && oid[IF_TABLE.len() + 1] >= 2
    };
    let agent = Agent::stalling(switch(&STACK), stalled);
    let state = tempfile::tempdir().unwrap();
    let collector = agent.collector_with(&state, Rates::default(), |s| {
        s.repetitions = 2;
        s.timeout = Duration::from_millis(300);
        s.retries = 0;
    });
    collector.dispatch(&job(), &[support::community()])
}

// Verifies: G-17
#[test]
fn a_table_cut_off_by_a_timeout_is_marked_incomplete() {
    let batch = cut_off_interfaces();
    let interfaces = of_kind(&batch, "inventory.interface");
    assert!(!interfaces.is_empty(), "{batch:?}");
    assert!(interfaces.iter().all(|o| !o.complete), "{interfaces:?}");
    assert!(
        of_kind(&batch, "inventory.component")
            .iter()
            .all(|o| o.complete)
    );
    // The cut leaves the aggregate list incomplete too, read by the stack table from the types.
    let mut failures = failures(&batch);
    failures.sort_by(|a, b| a.step.cmp(&b.step));
    let steps: Vec<_> = failures.iter().map(|f| f.step.as_str()).collect();
    assert_eq!(steps, ["aggregates", "interfaces"], "{failures:?}");
    for failure in &failures {
        assert!(failure.reason.contains("timeout"), "{failure:?}");
    }
}

// Verifies: API-subject-data-ends-after-absence
/// Each failure of a table cut off in a query that answered names the asked address alone, as
/// every failure of the list does, and says that the target answered.
#[test]
fn a_table_cut_off_in_a_query_that_answered_is_a_failure_of_a_target_that_answered() {
    let batch = cut_off_interfaces();
    let observations = of_kind(&batch, "collect.failure");
    let mut steps = Vec::new();
    for observation in observations {
        assert_eq!(observation.subject, [Identifier::of("address", TARGET)]);
        assert!(observation.complete);
        let failure = Failure::decode(observation.payload.as_slice()).unwrap();
        assert!(failure.answered, "{failure:?}");
        steps.push(failure.step);
    }
    steps.sort();
    assert_eq!(steps, ["aggregates", "interfaces"]);
}

// Verifies: G-17
#[test]
fn a_component_list_read_to_its_end_is_complete_and_one_cut_off_is_not() {
    let agent = Agent::start(switch(&STACK));
    let before = dispatch(&agent);
    assert_eq!(serials(&before), ["S1", "S2", "S3"]);

    // The third unit is replaced by one of serial S4.
    agent
        .objects
        .lock()
        .unwrap()
        .insert(oid(&ENTITY, &[11, 4]), text("S4"));
    let after = dispatch(&agent);
    assert_eq!(serials(&after), ["S1", "S2", "S4"]);
    let listed = of_kind(&after, "inventory.component");
    assert!(listed.iter().all(|o| o.complete), "{listed:?}");
    let runs: BTreeSet<_> = listed
        .iter()
        .map(|o| {
            (
                o.source.as_ref().unwrap().run.clone(),
                format!("{:?}", o.subject),
            )
        })
        .collect();
    assert_eq!(runs.len(), 1, "one list of one subject and run");

    // The same list cut off after its first row is marked incomplete, so it replaces nothing.
    let stalled = |oid: &[u32]| {
        oid.starts_with(&ENTITY) && oid.len() == ENTITY.len() + 2 && oid[ENTITY.len() + 1] >= 1
    };
    let cut = Agent::stalling(switch(&STACK), stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = cut
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let listed = of_kind(&batch, "inventory.component");
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|o| !o.complete), "{listed:?}");
}

// Verifies: G-17
/// A component table cut off before its first row has no entry: it is a failure of its step and
/// sends no complete empty list, which would replace the device's earlier list with nothing.
#[test]
fn a_component_table_cut_off_before_its_first_row_is_a_failure_and_no_empty_list() {
    let stalled = |oid: &[u32]| oid.starts_with(&ENTITY);
    let agent = Agent::stalling(switch(&STACK), stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let listed = of_kind(&batch, "inventory.component");
    assert!(listed.is_empty(), "{listed:?}");
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "components");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: Q-2
#[test]
fn the_agent_sees_no_more_requests_per_second_than_the_rate_per_target() {
    let agent = Agent::start(switch(&STACK));
    let rates = Rates {
        per_collector: None,
        per_target: NonZeroU32::new(8),
    };
    let batch = dispatch_with(&agent, rates, &[support::community()]);
    assert_switch(&batch);
    let seen: Vec<_> = agent.seen().into_iter().map(|s| s.at).collect();
    assert!(
        seen.len() > 8,
        "the job sends more than one second's requests"
    );
    let most = support::most_in_one_second(&seen);
    assert!(most <= 8, "{most} requests in one second");
}

// Verifies: Q-2
#[test]
fn a_v3_job_keeps_the_rate_per_target_with_its_engine_discovery() {
    let agent = Agent::start(switch(&STACK));
    let relay = Relay::to(agent.address);
    let rates = Rates {
        per_collector: None,
        per_target: NonZeroU32::new(8),
    };
    let state = tempfile::tempdir().unwrap();
    let wrong = support::user_with("sha-aes", Digest::Sha256, Cipher::Aes128, "wrong-password");
    let batch = agent
        .collector_with(&state, rates, |s| {
            s.port = relay.address.port();
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[wrong, support::user("sha-aes")]);
    assert_switch(&batch);
    let arrivals = relay.arrivals();
    assert!(
        arrivals.len() > agent.seen().len(),
        "the relay sees the engine discovery, which the agent's handler does not"
    );
    let most = support::most_in_one_second(&arrivals);
    assert!(most <= 8, "{most} datagrams in one second");
}

// Verifies: Q-2
//
// A pin: proto-snmp offers no Set, so no change to the adapter can make it send one.
#[test]
fn a_job_sends_no_set_request() {
    let agent = Agent::start(switch(&STACK));
    dispatch(&agent);
    dispatch_with(&agent, Rates::default(), &[support::user("md5-des")]);
    let kinds: BTreeSet<u8> = agent.seen().iter().map(|s| s.pdu as u8).collect();
    assert!(!kinds.is_empty());
    assert!(!kinds.contains(&(PduType::SetRequest as u8)), "{kinds:?}");
    let reads = BTreeSet::from([PduType::GetRequest as u8, PduType::GetBulkRequest as u8]);
    assert!(kinds.is_subset(&reads), "{kinds:?}");
}

/// The DES boots epoch that the client last opened in the state directory started: each client
/// opened starts the next.
fn boots(state: &tempfile::TempDir) -> u32 {
    std::fs::read_to_string(state.path().join("snmp-des-boots"))
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

// Verifies: SEC-credentials-sealed-in-sqlite
/// A discard makes the next query open a new client, which observes as before; a query without a
/// discard keeps its client (§13).
#[test]
fn a_discard_makes_the_next_query_open_a_new_client() {
    let agent = Agent::start(switch(&STACK));
    let state = tempfile::tempdir().unwrap();
    let collector = agent.collector(&state, Rates::default());
    let opened = boots(&state);
    let credentials = [support::user("md5-des")];
    assert_switch(&collector.dispatch(&job(), &credentials));
    assert_eq!(boots(&state), opened, "a query keeps the client");

    collector.discard();
    assert_eq!(
        boots(&state),
        opened,
        "the client opens with the next query"
    );
    assert_switch(&collector.dispatch(&job(), &credentials));
    assert_eq!(
        boots(&state),
        opened + 1,
        "the next query opened a new client"
    );
    assert_switch(&collector.dispatch(&job(), &credentials));
    assert_eq!(boots(&state), opened + 1);
}

// Verifies: SEC-credentials-sealed-in-sqlite API-subject-data-ends-after-absence
/// A client that does not open anew after a discard fails the query at the step of the client,
/// unanswered, and the target is not asked (§13): a fault of the server, which a run tells apart.
#[test]
fn a_client_that_does_not_open_after_a_discard_fails_the_query() {
    let agent = Agent::start(switch(&STACK));
    let state = tempfile::tempdir().unwrap();
    let collector = agent.collector(&state, Rates::default());
    std::fs::remove_dir_all(state.path()).unwrap();
    collector.discard();
    let batch = collector.dispatch(&job(), &[support::community()]);
    let failures = failures(&batch);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].step, core_model::kinds::step::CLIENT);
    assert!(
        failures[0]
            .reason
            .starts_with("the SNMP client did not open: "),
        "{}",
        failures[0].reason
    );
    assert!(!failures[0].answered);
    assert!(agent.seen().is_empty());
}
