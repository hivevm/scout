//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the spanning
//! tree a bridge gives by BRIDGE-MIB and RSTP-MIB, one `inventory.spanning-tree/1` observation,
//! and the spanning tree state of each bridge port.
//!
//! The objects are this project's own test data, in the layout of RFC 4188 and RFC 4318: the group
//! `dot1dStp` `{ dot1dBridge 2 }` `1.3.6.1.2.1.17.2`, with the scalars `dot1dStpPriority`
//! `{ dot1dStp 2 }`, `dot1dStpDesignatedRoot` `{ dot1dStp 5 }`, a `BridgeId` of eight octets,
//! `dot1dStpRootCost` `{ dot1dStp 6 }`, and `dot1dStpRootPort` `{ dot1dStp 7 }`;
//! `dot1dStpPortState`, column 3 of `dot1dStpPortEntry` `1.3.6.1.2.1.17.2.15.1`, indexed by
//! `dot1dStpPort`; `dot1dStpVersion` `{ dot1dStp 16 }` of RSTP-MIB; and `dot1dBasePortIfIndex` of
//! `dot1dBasePortEntry` `1.3.6.1.2.1.17.1.4.1`, indexed by `dot1dBasePort`.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::Batch;
use core_model::schema::inventory::bridge_port::v1::BridgePort;
use core_model::schema::inventory::spanning_tree::v1::SpanningTree;
use prost::Message;
use support::{Agent, Objects, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot1dStp`: `{ dot1dBridge 2 }`, `dot1dBridge` being `{ mib-2 17 }`.
const STP: [u32; 8] = [1, 3, 6, 1, 2, 1, 17, 2];
/// `dot1dStpPortState`: `{ dot1dStpPortEntry 3 }`, `dot1dStpPortEntry` being
/// `{ dot1dStpPortTable 1 }`, and `dot1dStpPortTable` `{ dot1dStp 15 }`.
const PORT_STATE: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
/// `dot1dBasePortIfIndex`: `{ dot1dBasePortEntry 2 }`.
const BASE_PORT_IF_INDEX: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1, 2];

/// `dot1dStpVersion` rstp(2) and stpCompatible(0).
const RSTP: i32 = 2;
const STP_COMPATIBLE: i32 = 0;
/// `dot1dStpPortState` forwarding(5).
const FORWARDING: i32 = 5;

/// The designated root of the criteria: the priority 4096, then the MAC address
/// `00:00:5e:00:53:01` of RFC 7042's documentation range.
const ROOT: [u8; 8] = [0x10, 0x00, 0x00, 0x00, 0x5e, 0x00, 0x53, 0x01];

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-4"));
    objects
}

/// The scalars of the group `dot1dStp`, and `dot1dStpVersion` where `version` gives one.
fn with_group(objects: &mut Objects, root: &[u8], version: Option<i32>) {
    objects.insert(oid(&STP, &[2, 0]), Value::Integer(32_768));
    objects.insert(oid(&STP, &[5, 0]), Value::OctetString(root.to_vec().into()));
    objects.insert(oid(&STP, &[6, 0]), Value::Integer(4));
    objects.insert(oid(&STP, &[7, 0]), Value::Integer(3));
    if let Some(version) = version {
        objects.insert(oid(&STP, &[16, 0]), Value::Integer(version));
    }
}

/// The state of the bridge port in `dot1dStpPortTable`.
fn with_state(objects: &mut Objects, port: u32, state: i32) {
    objects.insert(oid(&PORT_STATE, &[port]), Value::Integer(state));
}

/// The map of the bridge port to its interface.
fn with_port(objects: &mut Objects, port: u32, interface: i32) {
    objects.insert(oid(&BASE_PORT_IF_INDEX, &[port]), Value::Integer(interface));
}

/// The bridge of the criteria: the group with the priority 32768, the designated root [`ROOT`],
/// the root cost 4, the root port 3, and the version `version`; bridge ports 1 to 3 forwarding in
/// the port table, each mapped to the interface 100 more.
fn bridge(version: Option<i32>) -> Objects {
    let mut objects = device();
    with_group(&mut objects, &ROOT, version);
    for port in 1..=3 {
        with_state(&mut objects, port, FORWARDING);
        with_port(&mut objects, port, 100 + i32::try_from(port).unwrap());
    }
    objects
}

/// The spanning tree observations of the batch, each decoded with whether it is complete.
fn spanning_trees(batch: &Batch) -> Vec<(SpanningTree, bool)> {
    of_kind(batch, "inventory.spanning-tree")
        .iter()
        .map(|o| {
            (
                SpanningTree::decode(o.payload.as_slice()).unwrap(),
                o.complete,
            )
        })
        .collect()
}

/// The bridge ports of the batch, each by its number with its state and whether it is complete.
fn states(batch: &Batch) -> Vec<(u32, String, bool)> {
    of_kind(batch, "inventory.bridge-port")
        .iter()
        .map(|o| {
            let port = BridgePort::decode(o.payload.as_slice()).unwrap();
            (port.bridge_port, port.state, o.complete)
        })
        .collect()
}

/// The spanning tree of the criteria, with its version.
fn tree(version: &str) -> SpanningTree {
    SpanningTree {
        version: version.into(),
        priority: 32_768,
        root_priority: 4_096,
        root_mac: "00:00:5e:00:53:01".into(),
        root_cost: 4,
        root_port: 3,
        root_interface_index: 103,
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_spanning_tree_read_to_its_end_is_one_complete_observation_with_its_root() {
    let batch = dispatch(&Agent::start(bridge(Some(RSTP))));
    assert_eq!(failures(&batch), []);
    assert_eq!(spanning_trees(&batch), [(tree("rapid"), true)]);
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn each_port_state_is_sent_by_its_name_and_a_port_the_table_does_not_list_with_none() {
    let mut objects = device();
    // disabled(1) to broken(6), and a value the MIB does not name.
    for (port, state) in (1..=7).zip([1, 2, 3, 4, 5, 6, 9]) {
        with_state(&mut objects, port, state);
        with_port(&mut objects, port, i32::try_from(port).unwrap());
    }
    with_group(&mut objects, &ROOT, Some(RSTP));
    // A port of the map that the port table does not list.
    with_port(&mut objects, 8, 8);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    let names = [
        "disabled",
        "blocking",
        "listening",
        "learning",
        "forwarding",
        "broken",
        "other",
        "",
    ];
    let expected: Vec<_> = (1..=8)
        .zip(names)
        .map(|(port, state)| (port, state.to_owned(), true))
        .collect();
    assert_eq!(states(&batch), expected);
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn each_version_is_sent_by_its_name_and_none_as_empty() {
    for (version, name) in [
        (Some(STP_COMPATIBLE), "compatible"),
        (Some(RSTP), "rapid"),
        (Some(7), "other"),
        (None, ""),
    ] {
        let batch = dispatch(&Agent::start(bridge(version)));
        assert_eq!(spanning_trees(&batch), [(tree(name), true)], "{version:?}");
    }
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_designated_root_of_seven_octets_is_sent_without_its_priority_and_mac() {
    let mut objects = bridge(Some(RSTP));
    with_group(&mut objects, &ROOT[..7], Some(RSTP));
    let batch = dispatch(&Agent::start(objects));
    let expected = SpanningTree {
        root_priority: 0,
        root_mac: String::new(),
        ..tree("rapid")
    };
    assert_eq!(spanning_trees(&batch), [(expected, true)]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_device_without_a_bridge_table_sends_one_complete_spanning_tree_that_sets_nothing() {
    let batch = dispatch(&Agent::start(device()));
    assert_eq!(failures(&batch), []);
    let [listed] = of_kind(&batch, "inventory.spanning-tree")
        .try_into()
        .unwrap();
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

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_port_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let batch = dispatch_stalling(bridge(Some(RSTP)), |oid| {
        past_the_first_row_of(&PORT_STATE, oid)
    });
    // Only the port whose row of the cut table was read is sent.
    assert_eq!(states(&batch), [(1, "forwarding".to_owned(), false)]);
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
    // The port table gave a row, so the group was read, and to its end.
    assert_eq!(spanning_trees(&batch), [(tree("rapid"), true)]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_port_table_cut_off_before_its_first_row_makes_the_spanning_tree_incomplete() {
    let batch = dispatch_stalling(bridge(Some(RSTP)), |oid| oid == PORT_STATE);
    // Whether the device has a spanning tree is not known: no entry, and no empty list.
    assert_eq!(spanning_trees(&batch), []);
    let mut steps: Vec<_> = failures(&batch).into_iter().map(|f| f.step).collect();
    steps.sort();
    assert_eq!(steps, ["bridge-ports", "spanning-tree"]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_map_cut_off_before_the_root_port_sends_no_spanning_tree() {
    let batch = dispatch_stalling(bridge(Some(RSTP)), |oid| {
        past_the_first_row_of(&BASE_PORT_IF_INDEX, oid)
    });
    // The row of root port 3 lies beyond the cut: its interface is not known.
    assert_eq!(spanning_trees(&batch), []);
    let mut failures = failures(&batch);
    failures.sort_by(|a, b| a.step.cmp(&b.step));
    let steps: Vec<_> = failures.iter().map(|f| f.step.as_str()).collect();
    assert_eq!(steps, ["bridge-ports", "spanning-tree"]);
    assert!(failures.iter().all(|f| f.answered), "{failures:?}");
}
