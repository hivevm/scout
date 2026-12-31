//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the VLANs a
//! bridge gives by Q-BRIDGE-MIB, each an `inventory.vlan/1` observation.
//!
//! The tables are this project's own test data, in the layout of Q-BRIDGE-MIB (RFC 4363):
//! `dot1qVlanStaticName` of `dot1qVlanStaticEntry` `1.3.6.1.2.1.17.7.1.4.3.1`, indexed by
//! `dot1qVlanIndex`, and `dot1qVlanStatus` of `dot1qVlanCurrentEntry` `1.3.6.1.2.1.17.7.1.4.2.1`,
//! indexed by `dot1qVlanTimeMark` and `dot1qVlanIndex`.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::inventory::vlan::v1::Vlan;
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot1dBasePortEntry` of RFC 4188: `{ dot1dBasePortTable 1 }`, `dot1dBasePortTable` being
/// `{ dot1dBase 4 }`, `dot1dBase` `{ dot1dBridge 1 }`, and `dot1dBridge` `{ mib-2 17 }`.
const BASE_PORT: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1];
/// `dot1qVlanCurrentEntry` of RFC 4363: `{ dot1qVlanCurrentTable 1 }`, `dot1qVlanCurrentTable`
/// being `{ dot1qVlan 2 }`, `dot1qVlan` `{ qBridgeMIBObjects 4 }`, `qBridgeMIBObjects`
/// `{ qBridgeMIB 1 }`, and `qBridgeMIB` `{ dot1dBridge 7 }`.
const VLAN_CURRENT: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1];
/// `dot1qVlanStaticEntry` of RFC 4363: `{ dot1qVlanStaticTable 1 }`, `dot1qVlanStaticTable` being
/// `{ dot1qVlan 3 }`.
const VLAN_STATIC: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1];
/// `dot1qPortVlanEntry` of RFC 4363: `{ dot1qPortVlanTable 1 }`, `dot1qPortVlanTable` being
/// `{ dot1qVlan 5 }`.
const PORT_VLAN: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 5, 1];
/// `dot1qVlanStaticName`: `{ dot1qVlanStaticEntry 1 }`.
const VLAN_STATIC_NAME: [u32; 13] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1, 1];
/// `dot3adAggPortAttachedAggID` of IEEE8023-LAG-MIB: `{ dot3adAggPortEntry 13 }`,
/// `dot3adAggPortEntry` being `1.2.840.10006.300.43.1.2.1.1`.
const AGG_PORT_ATTACHED_AGG_ID: [u32; 11] = [1, 2, 840, 10_006, 300, 43, 1, 2, 1, 1, 13];
/// `dot1dStpPortState` of RFC 4188: `{ dot1dStpPortEntry 3 }`, `dot1dStpPortEntry` being
/// `{ dot1dStpPortTable 1 }`, `dot1dStpPortTable` `{ dot1dStp 15 }`, and `dot1dStp`
/// `{ dot1dBridge 2 }`.
const STP_PORT_STATE: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
/// The scalars of the group `dot1dStp` of RFC 4188 the reader reads: `dot1dStpPriority`
/// `{ dot1dStp 2 }`, `dot1dStpDesignatedRoot` `{ dot1dStp 5 }`, `dot1dStpRootCost`
/// `{ dot1dStp 6 }`, and `dot1dStpRootPort` `{ dot1dStp 7 }`; and `dot1dStpVersion`
/// `{ dot1dStp 16 }` of RFC 4318.
const STP_GROUP: [[u32; 9]; 5] = [
    [1, 3, 6, 1, 2, 1, 17, 2, 2],
    [1, 3, 6, 1, 2, 1, 17, 2, 5],
    [1, 3, 6, 1, 2, 1, 17, 2, 6],
    [1, 3, 6, 1, 2, 1, 17, 2, 7],
    [1, 3, 6, 1, 2, 1, 17, 2, 16],
];
/// `ifStackTable` of RFC 2863: `{ ifMIBObjects 2 }`, `ifMIBObjects` being `{ ifMIB 1 }`, and
/// `ifMIB` `{ mib-2 31 }`.
const STACK: [u32; 9] = [1, 3, 6, 1, 2, 1, 31, 1, 2];

/// `dot1qVlanStatus` other(1), permanent(2), and dynamicGvrp(3).
const OTHER: i32 = 1;
const PERMANENT: i32 = 2;
const DYNAMIC_GVRP: i32 = 3;

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-3"));
    objects
}

/// One row of `dot1qVlanStaticTable`: the VLAN and its name.
fn with_static(objects: &mut Objects, vlan: u32, name: &str) {
    objects.insert(oid(&VLAN_STATIC, &[1, vlan]), text(name));
}

/// The status of the VLAN in `dot1qVlanCurrentTable`, under the time mark.
fn with_current(objects: &mut Objects, time_mark: u32, vlan: u32, status: i32) {
    objects.insert(
        oid(&VLAN_CURRENT, &[6, time_mark, vlan]),
        Value::Integer(status),
    );
}

/// The VLAN observations of the batch, each decoded with whether it is complete.
fn vlans(batch: &Batch) -> Vec<(Vlan, bool)> {
    of_kind(batch, "inventory.vlan")
        .iter()
        .map(|o| (Vlan::decode(o.payload.as_slice()).unwrap(), o.complete))
        .collect()
}

fn vlan(number: u32, name: &str, status: &str) -> Vlan {
    Vlan {
        vlan: number,
        name: name.into(),
        status: status.into(),
    }
}

/// How many requests the agent saw for an object under the prefix.
fn requests_under(agent: &Agent, prefix: &[u32]) -> usize {
    agent
        .seen()
        .iter()
        .filter(|seen| seen.oid.starts_with(prefix))
        .count()
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn the_vlans_of_both_tables_are_a_complete_list_of_one_observation_per_vlan() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_static(&mut objects, 20, "beta");
    with_current(&mut objects, 0, 10, PERMANENT);
    with_current(&mut objects, 0, 20, DYNAMIC_GVRP);
    with_current(&mut objects, 0, 30, OTHER);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        vlans(&batch),
        [
            (vlan(10, "alpha", "permanent"), true),
            (vlan(20, "beta", "dynamic"), true),
            (vlan(30, "", "other"), true),
        ]
    );
    // Each VLAN stands under the subject of the query's other observations: the switch.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "inventory.vlan");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
}

// Verifies: API-bridge-and-resolution-entries G-11
#[test]
fn a_vlan_of_the_static_table_alone_is_inactive_and_an_unnamed_status_is_other() {
    let mut objects = device();
    with_static(&mut objects, 40, "delta");
    with_static(&mut objects, 50, "");
    with_current(&mut objects, 0, 50, 9);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        vlans(&batch),
        [
            (vlan(40, "delta", "inactive"), true),
            (vlan(50, "", "other"), true),
        ]
    );
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_under_two_time_marks_is_one_entry() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 0, 10, PERMANENT);
    with_current(&mut objects, 500, 10, DYNAMIC_GVRP);
    let batch = dispatch(&Agent::start(objects));
    // The status of its last row stands.
    assert_eq!(vlans(&batch), [(vlan(10, "alpha", "dynamic"), true)]);
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_device_without_a_vlan_table_sends_one_complete_observation_that_sets_nothing() {
    let batch = dispatch(&Agent::start(device()));
    assert_eq!(failures(&batch), []);
    let [listed] = of_kind(&batch, "inventory.vlan").try_into().unwrap();
    assert!(listed.complete, "{listed:?}");
    assert!(listed.payload.is_empty(), "{listed:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_static_vlan_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_static(&mut objects, 20, "beta");
    with_current(&mut objects, 0, 10, PERMANENT);
    let stalled = |oid: &[u32]| oid.starts_with(&VLAN_STATIC) && oid.len() > VLAN_STATIC.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let listed = vlans(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_device_without_a_table_reads_one_column_of_the_static_vlan_table_and_no_map() {
    let agent = Agent::start(device());
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    // One request for each column the reader reads on every device. Later tables join the list.
    let on_every_device: &[&[u32]] = &[
        &VLAN_STATIC_NAME,
        &AGG_PORT_ATTACHED_AGG_ID,
        &STP_PORT_STATE,
    ];
    for column in on_every_device {
        assert_eq!(requests_under(&agent, column), 1, "{:?}", agent.seen());
    }
    // No other column of those tables, and no table read only where a table of the bridge has a
    // row.
    let others = requests_under(&agent, &VLAN_STATIC) - requests_under(&agent, &VLAN_STATIC_NAME);
    assert_eq!(others, 0, "{:?}", agent.seen());
    for unread in [&BASE_PORT[..], &VLAN_CURRENT, &PORT_VLAN, &STACK] {
        assert_eq!(requests_under(&agent, unread), 0, "{:?}", agent.seen());
    }
    // Nor the group `dot1dStp` or its version, read only where the port table has a row.
    for unread in &STP_GROUP {
        assert_eq!(requests_under(&agent, unread), 0, "{:?}", agent.seen());
    }
}

/// `dot1qTpFdbEntry` of RFC 4363: `{ dot1qTpFdbTable 1 }`, `dot1qTpFdbTable` being
/// `{ dot1qTp 2 }`, and `dot1qTp` `{ qBridgeMIBObjects 2 }`.
const Q_FDB: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1];

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_current_vlan_table_cut_off_makes_the_vlans_incomplete_with_a_failure_of_each_list() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 0, 10, PERMANENT);
    with_current(&mut objects, 0, 20, PERMANENT);
    let stalled =
        |oid: &[u32]| oid.starts_with(&VLAN_CURRENT) && oid.len() > VLAN_CURRENT.len() + 1;
    let query = |objects: Objects| {
        let agent = Agent::stalling(objects, stalled);
        let state = tempfile::tempdir().unwrap();
        agent
            .collector_with(&state, Rates::default(), |s| {
                s.repetitions = 1;
                s.timeout = Duration::from_millis(300);
                s.retries = 0;
            })
            .dispatch(&job(), &[support::community()])
    };
    // Empty forwarding tables: the cut is the VLANs' failure.
    let batch = query(objects.clone());
    let listed = vlans(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
    assert!(failure.answered, "{failure:?}");
    // A forwarding table of Q-BRIDGE-MIB reads the same cut for its VLANs: each list the cut
    // leaves incomplete sends a failure of its own step.
    objects.insert(
        oid(&Q_FDB, &[2, 1, 0, 0, 0x5e, 0, 0x53, 1]),
        Value::Integer(1),
    );
    objects.insert(
        oid(&Q_FDB, &[3, 1, 0, 0, 0x5e, 0, 0x53, 1]),
        Value::Integer(3),
    );
    let batch = query(objects);
    let listed = vlans(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let mut steps: Vec<_> = failures(&batch).into_iter().map(|f| f.step).collect();
    steps.sort();
    assert_eq!(steps, ["bridge-ports", "forwarding", "vlans"], "{batch:?}");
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

/// VLANs 10 `alpha` and 20 `beta` in both tables, each permanent(2).
fn two_vlans_in_both_tables() -> Objects {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_static(&mut objects, 20, "beta");
    with_current(&mut objects, 0, 10, PERMANENT);
    with_current(&mut objects, 0, 20, PERMANENT);
    objects
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_the_cut_status_column_did_not_reach_is_not_sent_inactive() {
    let status: Vec<u32> = [&VLAN_CURRENT[..], &[6]].concat();
    let batch = dispatch_stalling(two_vlans_in_both_tables(), move |oid| {
        past_the_first_row_of(&status, oid)
    });
    assert_eq!(vlans(&batch), [(vlan(10, "alpha", "permanent"), false)]);
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_row_of_the_current_table_whose_status_was_not_read_is_not_sent_other() {
    let mut objects = two_vlans_in_both_tables();
    for vlan in [10, 20] {
        objects.insert(oid(&VLAN_CURRENT, &[3, 0, vlan]), Value::Gauge32(vlan));
    }
    let database: Vec<u32> = [&VLAN_CURRENT[..], &[3]].concat();
    let batch = dispatch_stalling(objects, move |oid| past_the_first_row_of(&database, oid));
    assert_eq!(vlans(&batch), []);
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_vlan_the_cut_static_table_did_not_reach_is_not_sent_without_its_name() {
    let batch = dispatch_stalling(two_vlans_in_both_tables(), |oid| {
        past_the_first_row_of(&VLAN_STATIC_NAME, oid)
    });
    assert_eq!(vlans(&batch), [(vlan(10, "alpha", "permanent"), false)]);
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
}

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_row_of_the_current_table_read_to_its_end_without_a_status_is_other() {
    let mut objects = device();
    with_static(&mut objects, 10, "alpha");
    with_current(&mut objects, 0, 10, PERMANENT);
    objects.insert(oid(&VLAN_CURRENT, &[3, 0, 30]), Value::Gauge32(30));
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        vlans(&batch),
        [
            (vlan(10, "alpha", "permanent"), true),
            (vlan(30, "", "other"), true),
        ]
    );
}

/// `dot1dTpFdbEntry` of RFC 4188: `{ dot1dTpFdbTable 1 }`, `dot1dTpFdbTable` being
/// `{ dot1dTp 3 }`, and `dot1dTp` `{ dot1dBridge 4 }`.
const FDB: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 4, 3, 1];

// Verifies: API-bridge-and-resolution-entries
#[test]
fn a_current_vlan_table_cut_off_beside_bridge_mib_alone_is_a_failure_of_the_vlans() {
    let mut objects = two_vlans_in_both_tables();
    objects.insert(oid(&FDB, &[2, 0, 0, 0x5e, 0, 0x53, 1]), Value::Integer(1));
    objects.insert(oid(&FDB, &[3, 0, 0, 0x5e, 0, 0x53, 1]), Value::Integer(3));
    let status: Vec<u32> = [&VLAN_CURRENT[..], &[6]].concat();
    let batch = dispatch_stalling(objects, move |oid| past_the_first_row_of(&status, oid));
    // The forwarding table of BRIDGE-MIB reads no VLAN: its list is complete, and the cut is the
    // VLANs' failure.
    let forwarding = of_kind(&batch, "topology.forwarding");
    assert!(!forwarding.is_empty(), "{batch:?}");
    assert!(forwarding.iter().all(|o| o.complete), "{forwarding:?}");
    assert_eq!(vlans(&batch), [(vlan(10, "alpha", "permanent"), false)]);
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "vlans");
    assert_eq!(bridge_ports.step, "bridge-ports");
}
