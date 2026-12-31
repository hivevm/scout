//! The SNMP adapter at the scan dispatch port, against an agent in the test process: the entries of
//! the forwarding table a bridge gives by BRIDGE-MIB, each a `topology.forwarding/1` observation.
//!
//! The tables are this project's own test data, in the layout of BRIDGE-MIB (RFC 4188): the
//! columns `dot1dBasePortIfIndex` of `dot1dBasePortEntry` `1.3.6.1.2.1.17.1.4.1`, and
//! `dot1dTpFdbPort` and `dot1dTpFdbStatus` of `dot1dTpFdbEntry` `1.3.6.1.2.1.17.4.3.1`, indexed by
//! `dot1dTpFdbAddress`, the six octets of the MAC address. The MAC addresses are those of RFC 7042
//! for documentation.
//!
//! Q-BRIDGE-MIB (RFC 4363) gives the table first: `dot1qTpFdbPort` and `dot1qTpFdbStatus` of
//! `dot1qTpFdbEntry` `1.3.6.1.2.1.17.7.1.2.2.1`, indexed by `dot1qFdbId` and `dot1qTpFdbAddress`,
//! and the map of each VLAN to its filtering database, `dot1qVlanFdbId` of `dot1qVlanCurrentEntry`
//! `1.3.6.1.2.1.17.7.1.4.2.1`, indexed by `dot1qVlanTimeMark` and `dot1qVlanIndex`.

mod support;

use std::time::Duration;

use async_snmp::Value;
use collector::Rates;
use core_app::ScanDispatch;
use core_model::schema::topology::forwarding::v1::Forwarding;
use core_model::{Batch, Identifier};
use prost::Message;
use support::{Agent, Objects, TARGET, dispatch, failures, job, of_kind, oid, text};

const SYSTEM: [u32; 7] = [1, 3, 6, 1, 2, 1, 1];
/// `dot1dBasePortEntry` of RFC 4188: `{ dot1dBasePortTable 1 }`, `dot1dBasePortTable` being
/// `{ dot1dBase 4 }`, `dot1dBase` `{ dot1dBridge 1 }`, and `dot1dBridge` `{ mib-2 17 }`.
const BASE_PORT: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 1, 4, 1];
/// `dot1dTpFdbEntry` of RFC 4188: `{ dot1dTpFdbTable 1 }`, `dot1dTpFdbTable` being
/// `{ dot1dTp 3 }`, and `dot1dTp` `{ dot1dBridge 4 }`.
const FDB: [u32; 10] = [1, 3, 6, 1, 2, 1, 17, 4, 3, 1];

/// `dot1qTpFdbEntry` of RFC 4363: `{ dot1qTpFdbTable 1 }`, `dot1qTpFdbTable` being
/// `{ dot1qTp 2 }`, `dot1qTp` `{ qBridgeMIBObjects 2 }`, `qBridgeMIBObjects` `{ qBridgeMIB 1 }`,
/// and `qBridgeMIB` `{ dot1dBridge 7 }`.
const Q_FDB: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 2, 2, 1];
/// `dot1qVlanCurrentEntry` of RFC 4363: `{ dot1qVlanCurrentTable 1 }`, `dot1qVlanCurrentTable`
/// being `{ dot1qVlan 2 }`, and `dot1qVlan` `{ qBridgeMIBObjects 4 }`.
const VLAN_CURRENT: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 2, 1];
/// `dot1qVlanStaticEntry` of RFC 4363: `{ dot1qVlanStaticTable 1 }`, `dot1qVlanStaticTable` being
/// `{ dot1qVlan 3 }`.
const VLAN_STATIC: [u32; 12] = [1, 3, 6, 1, 2, 1, 17, 7, 1, 4, 3, 1];

/// `dot1dStpPortState` of RFC 4188: `{ dot1dStpPortEntry 3 }`, `dot1dStpPortEntry` being
/// `{ dot1dStpPortTable 1 }`, `dot1dStpPortTable` `{ dot1dStp 15 }`, and `dot1dStp`
/// `{ dot1dBridge 2 }`.
const STP_PORT_STATE: [u32; 11] = [1, 3, 6, 1, 2, 1, 17, 2, 15, 1, 3];
/// `dot1dStpPortState` forwarding(5).
const FORWARDING: i32 = 5;

/// `dot1dTpFdbStatus` learned(3).
const LEARNED: i32 = 3;

/// A device with its system group alone.
fn device() -> Objects {
    let mut objects = Objects::new();
    objects.insert(oid(&SYSTEM, &[1, 0]), text("Test switch"));
    objects.insert(oid(&SYSTEM, &[5, 0]), text("sw-lab-3"));
    objects
}

/// The MAC address `00:00:5e:00:53:<last>` of RFC 7042's documentation range, as the six arcs of
/// an index.
fn mac(last: u32) -> [u32; 6] {
    [0x00, 0x00, 0x5e, 0x00, 0x53, last]
}

/// Maps the bridge port to the interface index by `dot1dBasePortIfIndex`.
fn with_port(objects: &mut Objects, port: u32, interface: i32) {
    objects.insert(oid(&BASE_PORT, &[2, port]), Value::Integer(interface));
}

/// One entry of `dot1dTpFdbTable`, indexed by the arcs given, at the port with the status.
fn with_entry(objects: &mut Objects, index: &[u32], port: i32, status: i32) {
    objects.insert(oid(&FDB, &oid(&[2], index)), Value::Integer(port));
    objects.insert(oid(&FDB, &oid(&[3], index)), Value::Integer(status));
}

/// The forwarding observations of the batch, each decoded with whether it is complete.
fn entries(batch: &Batch) -> Vec<(Forwarding, bool)> {
    of_kind(batch, "topology.forwarding")
        .iter()
        .map(|o| {
            (
                Forwarding::decode(o.payload.as_slice()).unwrap(),
                o.complete,
            )
        })
        .collect()
}

fn learned(mac: &str, interface_index: u32, bridge_port: u32) -> Forwarding {
    Forwarding {
        mac: mac.into(),
        interface_index,
        bridge_port,
        vlan: 0,
        status: "learned".into(),
    }
}

/// The batch of an agent whose GetNext after the first row of each column of the forwarding table
/// stays unanswered, queried with one row per request and a short timeout.
fn dispatch_cut_off(objects: Objects) -> Batch {
    let stalled = |oid: &[u32]| oid.starts_with(&FDB) && oid.len() > FDB.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()])
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_forwarding_table_read_to_its_end_is_a_complete_list_of_one_observation_per_entry() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 2, LEARNED);
    with_entry(&mut objects, &mac(0x03), 2, LEARNED);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (learned("00:00:5e:00:53:01", 1, 1), true),
            (learned("00:00:5e:00:53:02", 2, 2), true),
            (learned("00:00:5e:00:53:03", 2, 2), true),
        ]
    );
    // Each entry stands under the subject of the query's other observations: the switch.
    let subject = vec![
        Identifier::of("address", TARGET),
        Identifier::of("engine-id", support::ENGINE_HEX),
    ];
    let reported = of_kind(&batch, "topology.forwarding");
    assert!(
        reported.iter().all(|o| o.subject == subject),
        "{reported:?}"
    );
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn an_empty_forwarding_table_is_one_complete_observation_that_sets_nothing() {
    // A bridge whose table holds no row, and an agent without BRIDGE-MIB at all.
    let mut bridge = device();
    with_port(&mut bridge, 1, 1);
    for objects in [bridge, device()] {
        let batch = dispatch(&Agent::start(objects));
        assert_eq!(failures(&batch), []);
        let [listed] = of_kind(&batch, "topology.forwarding").try_into().unwrap();
        assert!(listed.complete, "{listed:?}");
        assert!(listed.payload.is_empty(), "{listed:?}");
    }
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_forwarding_table_cut_off_is_incomplete_with_a_failure_that_says_the_target_answered() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 1, LEARNED);
    let batch = dispatch_cut_off(objects);
    let listed = entries(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "forwarding");
    assert!(failure.answered, "{failure:?}");
    assert!(failure.reason.contains("timeout"), "{failure:?}");
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_bridge_port_is_read_as_its_interface_index() {
    let mut objects = device();
    // Bridge port 7 is interface 3; bridge port 8 is mapped to none.
    with_port(&mut objects, 7, 3);
    with_entry(&mut objects, &mac(0x07), 7, LEARNED);
    with_entry(&mut objects, &mac(0x08), 8, LEARNED);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(
        entries(&batch),
        [
            (learned("00:00:5e:00:53:07", 3, 7), true),
            (learned("00:00:5e:00:53:08", 0, 8), true),
        ]
    );
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_forwarding_entry_whose_index_gives_no_mac_address_is_sent_with_mac_empty() {
    let mut objects = device();
    with_port(&mut objects, 4, 4);
    // Five octets where a MAC address has six.
    with_entry(&mut objects, &[0x00, 0x00, 0x5e, 0x00, 0x53], 4, LEARNED);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(entries(&batch), [(learned("", 4, 4), true)]);
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_map_is_read_only_where_its_forwarding_table_has_a_row() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(of_kind(&batch, "topology.forwarding").len(), 1, "{batch:?}");
    let read: Vec<_> = agent
        .seen()
        .into_iter()
        .filter(|seen| seen.oid.starts_with(&BASE_PORT))
        .collect();
    assert_eq!(read.len(), 0, "{read:?}");
    // With a row in the forwarding table, the map is read.
    with_entry(&mut agent.objects.lock().unwrap(), &mac(0x01), 1, LEARNED);
    dispatch(&agent);
    assert!(
        agent
            .seen()
            .iter()
            .any(|seen| seen.oid.starts_with(&BASE_PORT)),
        "{:?}",
        agent.seen()
    );
    // The VLAN map of Q-BRIDGE-MIB is read only where a table of the bridge has a row:
    // `dot1qTpFdbTable`, `dot1dTpFdbTable`, or `dot1qVlanStaticTable`.
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_vlan(&mut objects, 0, 10, 1);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(of_kind(&batch, "topology.forwarding").len(), 1, "{batch:?}");
    assert_eq!(
        requests_under(&agent, &VLAN_CURRENT),
        0,
        "{:?}",
        agent.seen()
    );
    // With a row in the table of Q-BRIDGE-MIB, the VLAN map and the bridge ports are read.
    with_q_entry(
        &mut agent.objects.lock().unwrap(),
        1,
        &mac(0x01),
        1,
        LEARNED,
    );
    let batch = dispatch(&agent);
    assert_eq!(
        entries(&batch),
        [(in_vlan("00:00:5e:00:53:01", 1, 1, 10), true)]
    );
    assert!(
        requests_under(&agent, &VLAN_CURRENT) > 0,
        "{:?}",
        agent.seen()
    );
    assert!(requests_under(&agent, &BASE_PORT) > 0, "{:?}", agent.seen());
    // With empty forwarding tables and a row in the static VLAN table, the bridge port map and the
    // current VLAN table are read (API-bridge-and-resolution-entries §9, §10).
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_vlan(&mut objects, 0, 10, 1);
    objects.insert(oid(&VLAN_STATIC, &[1, 10]), text("alpha"));
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(of_kind(&batch, "topology.forwarding").len(), 1, "{batch:?}");
    assert!(requests_under(&agent, &BASE_PORT) > 0, "{:?}", agent.seen());
    assert!(
        requests_under(&agent, &VLAN_CURRENT) > 0,
        "{:?}",
        agent.seen()
    );
    // With empty forwarding and VLAN tables and a row in the spanning tree port table, the bridge
    // port map is read (API-bridge-and-resolution-entries §9).
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    objects.insert(oid(&STP_PORT_STATE, &[1]), Value::Integer(FORWARDING));
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(of_kind(&batch, "topology.forwarding").len(), 1, "{batch:?}");
    assert!(requests_under(&agent, &BASE_PORT) > 0, "{:?}", agent.seen());
}

/// The batch of an agent that answers the forwarding table whole and whose GetNext after the
/// first row of the map of the bridge ports stays unanswered, queried as `dispatch_cut_off`.
fn dispatch_map_cut_off(objects: Objects) -> Batch {
    let stalled = |oid: &[u32]| oid.starts_with(&BASE_PORT) && oid.len() > BASE_PORT.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()])
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_map_of_the_bridge_ports_cut_off_makes_every_entry_incomplete() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 2, LEARNED);
    let batch = dispatch_map_cut_off(objects);
    let listed = entries(&batch);
    assert_eq!(listed.len(), 2, "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    let [failure, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "forwarding");
    assert!(failure.answered, "{failure:?}");
    assert_eq!(bridge_ports.step, "bridge-ports");
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_forwarding_table_cut_off_still_maps_its_bridge_ports_and_stays_incomplete() {
    let mut objects = device();
    with_port(&mut objects, 1, 4);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 1, LEARNED);
    let batch = dispatch_cut_off(objects);
    let listed = entries(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(
        listed
            .iter()
            .all(|(entry, complete)| entry.interface_index == 4 && !complete),
        "{listed:?}"
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "forwarding");
    assert!(failure.answered, "{failure:?}");
}

/// One entry of `dot1qTpFdbTable` in the filtering database, indexed by it and the arcs given, at
/// the port with the status.
fn with_q_entry(objects: &mut Objects, database: u32, index: &[u32], port: i32, status: i32) {
    let index = oid(&[database], index);
    objects.insert(oid(&Q_FDB, &oid(&[2], &index)), Value::Integer(port));
    objects.insert(oid(&Q_FDB, &oid(&[3], &index)), Value::Integer(status));
}

/// Maps the VLAN to the filtering database by `dot1qVlanFdbId`, under the time mark.
fn with_vlan(objects: &mut Objects, time_mark: u32, vlan: u32, database: u32) {
    objects.insert(
        oid(&VLAN_CURRENT, &[3, time_mark, vlan]),
        Value::Gauge32(database),
    );
}

fn in_vlan(mac: &str, interface_index: u32, bridge_port: u32, vlan: u32) -> Forwarding {
    Forwarding {
        vlan,
        ..learned(mac, interface_index, bridge_port)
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

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_filtering_database_of_one_vlan_gives_its_vlan() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    with_q_entry(&mut objects, 1, &mac(0x01), 1, LEARNED);
    with_q_entry(&mut objects, 1, &mac(0x02), 1, LEARNED);
    with_q_entry(&mut objects, 2, &mac(0x03), 2, LEARNED);
    // VLAN 10 alone uses database 1; VLANs 20 and 30 share database 2.
    with_vlan(&mut objects, 0, 10, 1);
    with_vlan(&mut objects, 0, 20, 2);
    with_vlan(&mut objects, 0, 30, 2);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (in_vlan("00:00:5e:00:53:01", 1, 1, 10), true),
            (in_vlan("00:00:5e:00:53:02", 1, 1, 10), true),
            (in_vlan("00:00:5e:00:53:03", 2, 2, 0), true),
        ]
    );
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_vlan_under_two_time_marks_counts_once() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_q_entry(&mut objects, 1, &mac(0x01), 1, LEARNED);
    with_vlan(&mut objects, 0, 10, 1);
    with_vlan(&mut objects, 500, 10, 1);
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [(in_vlan("00:00:5e:00:53:01", 1, 1, 10), true)]
    );
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn the_bridge_table_is_read_where_the_vlan_table_has_no_row() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    with_vlan(&mut objects, 0, 10, 1);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 2, LEARNED);
    let agent = Agent::start(objects);
    let batch = dispatch(&agent);
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (learned("00:00:5e:00:53:01", 1, 1), true),
            (learned("00:00:5e:00:53:02", 2, 2), true),
        ]
    );
    // The table of Q-BRIDGE-MIB was asked first.
    let seen = agent.seen();
    let first = |prefix: &[u32]| seen.iter().position(|s| s.oid.starts_with(prefix));
    assert!(first(&Q_FDB).is_some(), "{seen:?}");
    assert!(first(&Q_FDB) < first(&FDB), "{seen:?}");
    // Where the table of Q-BRIDGE-MIB has a row, the table of BRIDGE-MIB is not read.
    let before = requests_under(&agent, &FDB);
    with_q_entry(
        &mut agent.objects.lock().unwrap(),
        1,
        &mac(0x03),
        1,
        LEARNED,
    );
    let batch = dispatch(&agent);
    assert_eq!(
        entries(&batch),
        [(in_vlan("00:00:5e:00:53:03", 1, 1, 10), true)]
    );
    assert_eq!(requests_under(&agent, &FDB), before, "{:?}", agent.seen());
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn each_status_is_sent_by_its_name() {
    // other(1), invalid(2), learned(3), self(4), mgmt(5), and a value the MIB does not name.
    let statuses = [1, 2, 3, 4, 5, 9];
    let names = ["other", "invalid", "learned", "self", "static", "other"];
    let mut bridge = device();
    let mut vlan_aware = device();
    with_port(&mut bridge, 1, 1);
    with_port(&mut vlan_aware, 1, 1);
    with_vlan(&mut vlan_aware, 0, 10, 1);
    for (last, status) in (1..).zip(statuses) {
        with_entry(&mut bridge, &mac(last), 1, status);
        with_q_entry(&mut vlan_aware, 1, &mac(last), 1, status);
    }
    for (objects, vlan) in [(bridge, 0), (vlan_aware, 10)] {
        let batch = dispatch(&Agent::start(objects));
        assert_eq!(failures(&batch), []);
        let sent: Vec<(String, u32)> = entries(&batch)
            .into_iter()
            .map(|(entry, _)| (entry.status, entry.vlan))
            .collect();
        let expected: Vec<(String, u32)> = names.iter().map(|n| ((*n).into(), vlan)).collect();
        assert_eq!(sent, expected);
    }
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_vlan_map_cut_off_makes_every_entry_incomplete() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_q_entry(&mut objects, 1, &mac(0x01), 1, LEARNED);
    with_q_entry(&mut objects, 1, &mac(0x02), 1, LEARNED);
    with_vlan(&mut objects, 0, 10, 1);
    with_vlan(&mut objects, 0, 20, 2);
    // VLAN 30 shares database 1 with VLAN 10, but the map is cut off before its row.
    with_vlan(&mut objects, 0, 30, 1);
    let stalled =
        |oid: &[u32]| oid.starts_with(&VLAN_CURRENT) && oid.len() > VLAN_CURRENT.len() + 1;
    let agent = Agent::stalling(objects, stalled);
    let state = tempfile::tempdir().unwrap();
    let batch = agent
        .collector_with(&state, Rates::default(), |s| {
            s.repetitions = 1;
            s.timeout = Duration::from_millis(300);
            s.retries = 0;
        })
        .dispatch(&job(), &[support::community()]);
    let listed = entries(&batch);
    assert_eq!(listed.len(), 2, "{batch:?}");
    assert!(listed.iter().all(|(_, complete)| !complete), "{listed:?}");
    // A map cut off gives no filtering database a VLAN: a row it lacks may share the database.
    assert!(
        listed.iter().all(|(entry, _)| entry.vlan == 0),
        "{listed:?}"
    );
    // The cut leaves the forwarding list and the VLANs incomplete: a failure of each list's step.
    let [forwarding, vlans, bridge_ports] = failures(&batch).try_into().unwrap();
    assert_eq!(forwarding.step, "forwarding");
    assert!(forwarding.answered, "{forwarding:?}");
    assert_eq!(vlans.step, "vlans");
    assert!(vlans.answered, "{vlans:?}");
    assert_eq!(bridge_ports.step, "bridge-ports");
}

/// The batch of an agent that leaves each GetNext under `dot1qTpFdbEntry` the `stall` names
/// unanswered, queried as `dispatch_cut_off`.
fn dispatch_vlan_table_cut_off(objects: Objects, stall: fn(&[u32]) -> bool) -> Batch {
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

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_vlan_table_cut_off_after_its_first_row_makes_every_entry_incomplete() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_q_entry(&mut objects, 1, &mac(0x01), 1, LEARNED);
    with_q_entry(&mut objects, 1, &mac(0x02), 1, LEARNED);
    with_vlan(&mut objects, 0, 10, 1);
    let batch = dispatch_vlan_table_cut_off(objects, |oid| {
        oid.starts_with(&Q_FDB) && oid.len() > Q_FDB.len() + 1
    });
    let listed = entries(&batch);
    assert!(!listed.is_empty(), "{batch:?}");
    assert!(
        listed
            .iter()
            .all(|(entry, complete)| entry.vlan == 10 && !complete),
        "{listed:?}"
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "forwarding");
    assert!(failure.answered, "{failure:?}");
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_vlan_table_cut_off_before_its_first_row_reads_the_bridge_table_and_stays_incomplete() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_port(&mut objects, 2, 2);
    with_q_entry(&mut objects, 1, &mac(0x03), 1, LEARNED);
    with_entry(&mut objects, &mac(0x01), 1, LEARNED);
    with_entry(&mut objects, &mac(0x02), 2, LEARNED);
    let batch = dispatch_vlan_table_cut_off(objects, |oid| oid.starts_with(&Q_FDB));
    assert_eq!(
        entries(&batch),
        [
            (learned("00:00:5e:00:53:01", 1, 1), false),
            (learned("00:00:5e:00:53:02", 2, 2), false),
        ]
    );
    let [failure] = failures(&batch).try_into().unwrap();
    assert_eq!(failure.step, "forwarding");
    assert!(failure.answered, "{failure:?}");
}

// Verifies: API-forwarding-and-resolution-entries
#[test]
fn a_vlan_whose_filtering_database_is_no_number_is_skipped() {
    let mut objects = device();
    with_port(&mut objects, 1, 1);
    with_q_entry(&mut objects, 0, &mac(0x01), 1, LEARNED);
    with_q_entry(&mut objects, 1, &mac(0x02), 1, LEARNED);
    with_q_entry(&mut objects, 3, &mac(0x03), 1, LEARNED);
    with_vlan(&mut objects, 0, 10, 1);
    // VLAN 20 gives its database as an OCTET STRING, VLAN 30 as an INTEGER.
    objects.insert(oid(&VLAN_CURRENT, &[3, 0, 20]), text("1"));
    objects.insert(oid(&VLAN_CURRENT, &[3, 0, 30]), Value::Integer(3));
    let batch = dispatch(&Agent::start(objects));
    assert_eq!(failures(&batch), []);
    assert_eq!(
        entries(&batch),
        [
            (in_vlan("00:00:5e:00:53:01", 1, 1, 0), true),
            (in_vlan("00:00:5e:00:53:02", 1, 1, 10), true),
            (in_vlan("00:00:5e:00:53:03", 1, 1, 30), true),
        ]
    );
}
