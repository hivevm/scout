//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the bridge
//! ports a bridge gives by BRIDGE-MIB and Q-BRIDGE-MIB, each an `inventory.bridge-port/1`
//! observation with its VLANs and its native VLAN.
//!
//! The tables are this project's own test data, in the layout of RFC 4188 and RFC 4363:
//! `dot1dBasePortIfIndex` of `dot1dBasePortEntry` `1.3.6.1.2.1.17.1.4.1`, indexed by
//! `dot1dBasePort`; `dot1qVlanCurrentEgressPorts` and `dot1qVlanCurrentUntaggedPorts`, columns 4
//! and 5 of `dot1qVlanCurrentEntry` `1.3.6.1.2.1.17.7.1.4.2.1`, indexed by `dot1qVlanTimeMark` and
//! `dot1qVlanIndex`; `dot1qVlanStaticEgressPorts` and `dot1qVlanStaticUntaggedPorts`, columns 2
//! and 4 of `dot1qVlanStaticEntry` `1.3.6.1.2.1.17.7.1.4.3.1`, indexed by `dot1qVlanIndex`; and
//! `dot1qPvid`, column 1 of `dot1qPortVlanEntry` `1.3.6.1.2.1.17.7.1.4.5.1`, which augments
//! `dot1dBasePortEntry`. A `PortList` gives bridge port 1 by the most significant bit of its
//! first octet.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot1dBasePortIfIndex`: `{ dot1dBasePortEntry 2 }`.
const BASE_PORT_IF_INDEX: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1, 2];
/// `dot1qVlanCurrentEntry`: `{ dot1qVlanCurrentTable 1 }`, `dot1qVlanCurrentTable` being
/// `{ dot1qVlan 2 }`, and `dot1qVlan` `{ qBridgeMIBObjects 4 }` of `qBridgeMIB`
/// `{ dot1dBridge 7 }`.
const VLAN_CURRENT: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1];
/// `dot1qVlanStaticEntry`: `{ dot1qVlanStaticTable 1 }`, `dot1qVlanStaticTable` being
/// `{ dot1qVlan 3 }`.
const VLAN_STATIC: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1];
/// `dot1qPvid`: `{ dot1qPortVlanEntry 1 }`, `dot1qPortVlanEntry` being `{ dot1qPortVlanTable 1 }`,
/// and `dot1qPortVlanTable` `{ dot1qVlan 5 }`.
const PVID: [u32; 13] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 5, 1, 1];

/// `dot1qVlanStatus` permanent(2).
const PERMANENT: i32 = 2;

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-4"));
    objects
}

/// A `PortList` of the bridge ports: bridge port 1 is the most significant bit of the first octet.
fn port_list(ports: &[u32]) -> Value {
    let length = ports.iter().max().map_or(0, |last| last.div_ceil(8));
    let mut octets = vec![0u8; usize::try_from(length).unwrap()];
    for port in ports {
        let bit = usize::try_from(port - 1).unwrap();
        octets[bit / 8] |= 0x80 >> (bit % 8);
    }
    Value::OctetString(octets.into())
}

/// The map of the bridge port to its interface.
fn with_port(objects: &mut Objects, port: u32, interface: i32) {
    objects.insert(oid(&BASE_PORT_IF_INDEX, &[port]), Value::Integer(interface));
}

/// A row of `dot1qVlanStaticTable`: the VLAN and its name.
fn with_static(objects: &mut Objects, vlan: u32, name: &str) {
    objects.insert(oid(&VLAN_STATIC, &[1, vlan]), text(name));
}

/// The egress and untagged ports of the VLAN in `dot1qVlanStaticTable`.
fn with_static_ports(objects: &mut Objects, vlan: u32, egress: &[u32], untagged: &[u32]) {
    objects.insert(oid(&VLAN_STATIC, &[2, vlan]), port_list(egress));
    objects.insert(oid(&VLAN_STATIC, &[4, vlan]), port_list(untagged));
}

/// The VLAN in `dot1qVlanCurrentTable` under the time mark 0, permanent(2).
fn with_current(objects: &mut Objects, vlan: u32) {
    objects.insert(oid(&VLAN_CURRENT, &[6, 0, vlan]), Value::Integer(PERMANENT));
}

/// The egress and untagged ports of the VLAN in `dot1qVlanCurrentTable`, under the time mark 0.
fn with_current_ports(objects: &mut Objects, vlan: u32, egress: &[u32], untagged: &[u32]) {
    objects.insert(oid(&VLAN_CURRENT, &[4, 0, vlan]), port_list(egress));
    objects.insert(oid(&VLAN_CURRENT, &[5, 0, vlan]), port_list(untagged));
}

/// The PVID of the bridge port.
fn with_pvid(objects: &mut Objects, port: u32, vlan: u32) {
    objects.insert(oid(&PVID, &[port]), Value::Gauge32(vlan));
}

/// The bridge port observations of the batch, each decoded with whether it is complete.
fn bridge_ports(batch: &Batch) -> Vec<(BridgePort, bool)> {
    of_kind(batch, "inventory.bridge-port")
        .iter()
        .map(|o| {
            (
                BridgePort::decode(o.payload.as_slice()).unwrap(),
                o.complete,
            )
        })
        .collect()
}

fn port(number: u32, interface_index: u32, tagged: &[u32], untagged: &[u32]) -> BridgePort {
    BridgePort {
        bridge_port: number,
        interface_index,
        tagged: tagged.to_vec(),
        untagged: untagged.to_vec(),
        ..BridgePort::default()
    }
}

/// The switch of the criteria: bridge ports 1 to 4 on the interfaces 101 to 104; VLAN 10 with the
/// egress and untagged ports 1 to 4, VLAN 20 with the egress port 4 and no untagged port; each
/// port with the PVID 10.
fn switch() -> Objects {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_static(&mut objects, 20, "beta");
    with_current(&mut objects, 10);
    with_current(&mut objects, 20);
    with_current_ports(&mut objects, 10, &[1, 2, 3, 4], &[1, 2, 3, 4]);
    with_current_ports(&mut objects, 20, &[4], &[]);
    for n in 1..=4 {
        with_port(&mut objects, n, 100 + i32::try_from(n).unwrap());
        with_pvid(&mut objects, n, 10);
    }
    objects
}

fn native(port: BridgePort, vlan: u32) -> BridgePort {
    BridgePort {
        native_vlan: vlan,
        ..port
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_bridge_ports_are_a_complete_list_of_one_observation_per_port_with_its_vlans() {
    let batch = dispatch(&Agent::start(switch()));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        bridge_ports(&batch),
        [
            (native(port(1, 101, &[], &[10]), 10), true),
            (native(port(2, 102, &[], &[10]), 10), true),
            (native(port(3, 103, &[], &[10]), 10), true),
            (native(port(4, 104, &[20], &[10]), 10), true),
        ]
    );
    // Each bridge port stands under the subject of the query's other observations: the switch.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "inventory.bridge-port");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_list_gives_bridge_port_1_by_the_first_bit_and_72_by_the_last_of_nine_octets() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 10);
    with_current(&mut objects, 20);
    objects.insert(
        oid(&VLAN_CURRENT, &[4, 0, 10]),
        Value::OctetString(vec![0x80].into()),
    );
    objects.insert(
        oid(&VLAN_CURRENT, &[4, 0, 20]),
        Value::OctetString(vec![0, 0, 0, 0, 0, 0, 0, 0, 0x01].into()),
    );
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        bridge_ports(&batch),
        [
            (port(1, 0, &[10], &[]), true),
            (port(72, 0, &[20], &[]), true),
        ]
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_without_an_egress_list_of_the_current_table_takes_the_lists_of_the_static_table() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_static(&mut objects, 30, "gamma");
    with_current(&mut objects, 10);
    with_current(&mut objects, 30);
    with_current_ports(&mut objects, 10, &[1], &[1]);
    // The static table's lists of VLAN 10 do not stand: the current table gives its egress list.
    with_static_ports(&mut objects, 10, &[1, 3], &[1, 3]);
    with_static_ports(&mut objects, 30, &[2], &[]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        bridge_ports(&batch),
        [
            (port(1, 0, &[], &[10]), true),
            (port(2, 0, &[30], &[]), true),
        ]
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_the_map_does_not_name_is_sent_with_its_number_and_interface_index_0() {
    let mut objects = switch();
    with_current_ports(&mut objects, 20, &[4, 9], &[]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    let listed = bridge_ports(&batch);
    assert_eq!(listed.last(), Some(&(port(9, 0, &[20], &[]), true)));
    // A port the map or the PVID table names alone is a bridge port without a VLAN.
    let mut objects = switch();
    with_port(&mut objects, 5, 105);
    with_pvid(&mut objects, 6, 1);
    let batch = dispatch(&Agent::start(objects));
    let listed = bridge_ports(&batch);
    assert_eq!(
        listed[4..],
        [
            (port(5, 105, &[], &[]), true),
            (native(port(6, 0, &[], &[]), 1), true),
        ]
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_device_without_a_bridge_table_sends_one_complete_observation_that_sets_nothing() {
    let batch = dispatch(&Agent::start(device()));
    assert_eq!(failures(&batch), []);
    let [listed] = of_kind(&batch, "inventory.bridge-port").try_into().unwrap();
    assert!(listed.complete, "{listed:?}");
    assert!(listed.payload.is_empty(), "{listed:?}");
}

/// The batch of a query of an agent that stalls after each object the `stall` names, one row per
/// request.
fn dispatch_stalling(
    objects: Objects,
    stall: impl Fn(&[u32]) -> bool + Send + Sync + 'static,
) -> Batch {
    let agent = Agent::stalling(objects, stall);
    let state = tempfile::tempdir().unwrap();
    agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()])
}

/// Whether the object is a row of the column: a GetNext after it reads past the column's first
/// row.
fn past_the_first_row_of(column: &[u32], oid: &[u32]) -> bool {
    oid.starts_with(column) && oid.len() > column.len()
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_pvid_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let batch = dispatch_stalling(switch(), |oid| past_the_first_row_of(&PVID, oid));
    // Only the port whose row of the cut table was read is sent.
    assert_eq!(
        bridge_ports(&batch),
        [(native(port(1, 101, &[], &[10]), 10), false)]
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_map_cut_off_sends_only_the_ports_whose_row_of_it_was_read() {
    let batch = dispatch_stalling(switch(), |oid| {
        past_the_first_row_of(&BASE_PORT_IF_INDEX, oid)
    });
    assert_eq!(
        bridge_ports(&batch),
        [(native(port(1, 101, &[], &[10]), 10), false)]
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_list_column_cut_off_sends_no_bridge_port_and_a_failure() {
    for column in [
        [&VLAN_CURRENT[..], &[4]].concat(),
        [&VLAN_CURRENT[..], &[5]].concat(),
    ] {
        let batch = dispatch_stalling(switch(), move |oid| past_the_first_row_of(&column, oid));
        assert_eq!(bridge_ports(&batch), [], "{batch:?}");
        // The VLANs read no port list: their list stays complete.
        let vlans = of_kind(&batch, "inventory.vlan");
        assert!(vlans.iter().all(|o| o.complete), "{vlans:?}");
        let [failure] = failures(&batch).try_into().unwrap();
        assert_eq!(failure.step, "bridge-ports");
        assert!(failure.answered, "{failure:?}");
    }
    let mut objects = switch();
    with_static_ports(&mut objects, 10, &[1], &[1]);
    with_static_ports(&mut objects, 20, &[4], &[]);
    for column in [
        [&VLAN_STATIC[..], &[2]].concat(),
        [&VLAN_STATIC[..], &[4]].concat(),
    ] {
        let batch = dispatch_stalling(objects.clone(), move |oid| {
            past_the_first_row_of(&column, oid)
        });
        assert_eq!(bridge_ports(&batch), [], "{batch:?}");
        let [failure] = failures(&batch).try_into().unwrap();
        assert_eq!(failure.step, "bridge-ports");
    }
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_table_cut_off_before_its_port_lists_sends_no_bridge_port_and_a_failure_of_each_list() {
    // `dot1qVlanStaticName`, and `dot1qVlanStatus`, the column of the current table read last
    // before its port lists. Each cut leaves the port lists of its table unread.
    for column in [
        [&VLAN_STATIC[..], &[1]].concat(),
        [&VLAN_CURRENT[..], &[6]].concat(),
    ] {
        let stalled = column.clone();
        let batch = dispatch_stalling(switch(), move |oid| past_the_first_row_of(&stalled, oid));
        assert_eq!(bridge_ports(&batch), [], "{column:?} {batch:?}");
        let mut steps: Vec<String> = failures(&batch).into_iter().map(|f| f.step).collect();
        steps.sort();
        assert_eq!(steps, ["bridge-ports", "vlans"], "{column:?}");
    }
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_under_several_time_marks_takes_the_lists_of_its_last_row_with_an_egress_list() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 10);
    objects.insert(oid(&VLAN_CURRENT, &[6, 7, 10]), Value::Integer(PERMANENT));
    with_current_ports(&mut objects, 10, &[1], &[1]);
    objects.insert(oid(&VLAN_CURRENT, &[4, 7, 10]), port_list(&[2]));
    objects.insert(oid(&VLAN_CURRENT, &[5, 7, 10]), port_list(&[]));
    objects.insert(oid(&VLAN_CURRENT, &[5, 9, 10]), port_list(&[2]));
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    // The VLAN is pushed once, by its row under the time mark 7.
    assert_eq!(bridge_ports(&batch), [(port(2, 0, &[10], &[]), true)]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_in_an_untagged_list_and_not_in_the_egress_list_is_no_member() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 10);
    with_current_ports(&mut objects, 10, &[1], &[1, 2]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(bridge_ports(&batch), [(port(1, 0, &[], &[10]), true)]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn an_egress_list_without_an_untagged_list_makes_each_member_tagged_and_takes_no_static_list() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 10);
    objects.insert(oid(&VLAN_CURRENT, &[4, 0, 10]), port_list(&[1, 2]));
    // The static table's untagged list of the VLAN does not stand beside the current egress list.
    with_static_ports(&mut objects, 10, &[1, 2], &[1]);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        bridge_ports(&batch),
        [
            (port(1, 0, &[10], &[]), true),
            (port(2, 0, &[10], &[]), true),
        ]
    );
}
